"""Loopback-only mission library and optional waypoint navigation."""
import argparse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import math
import struct
from pathlib import Path
import signal
import sqlite3
import subprocess
import sys
import tempfile
import threading

from .mission_live import Live
from .mission_store import Library, inside

WEB = Path(__file__).with_name('web')


class Runs:
    def __init__(self, lib, live, enabled):
        self.lib,self.live,self.enabled = lib,live,enabled
        self.lock = threading.Lock()
        self.proc = None
        self.message = ''
        self.stopping = False

    def start(self, data):
        with self.lock:
            if not self.enabled or self.proc:
                raise ValueError('执行未启用或已有路线正在运行')
            catalog = self.lib.catalog()
            state = self.live.snapshot()
            t = next((t for t in catalog['tasks'] if t['id']==data['id']),None)
            if not t or t['version'] != data['version'] or state['map'] != t['map_id']:
                raise ValueError('请核对实时地图和任务版本')
            info = next(m['info'] for m in catalog['maps'] if m['id']==t['map_id'])
            if not state['pose'] or not inside(info,*state['pose'][:2]):
                raise ValueError('当前定位缺失或超出地图范围')
            pts = {f'P{i}':p for i,p in enumerate(t['points'],1)}
            config = dict(map_id=int(t['map_id']),speed_mps=.2,radius_m=.25,
                          stations=pts,routes={t['name']:list(pts)})
            f = tempfile.NamedTemporaryFile(mode='w',suffix='.json',delete=False)
            try:
                with f:
                    json.dump(config,f)
                self.proc = subprocess.Popen([sys.executable,'-u','-c',
                    'from x2_ota_nav.task import main; raise SystemExit(main())','start',
                    '--config',f.name,'--execute','--',t['name']],stdout=subprocess.PIPE,
                    stderr=subprocess.STDOUT,text=True,start_new_session=True)
            except Exception:
                Path(f.name).unlink(missing_ok=True)
                raise
            self.stopping = False
            self.message = t['name']+' · 准备执行'
            threading.Thread(target=self.watch,args=(self.proc,t,f.name),daemon=True).start()

    def watch(self, proc, task, path):
        last = ''
        try:
            for line in proc.stdout:
                last = line.strip()
                with self.lock:
                    self.message = task['name']+' · '+last
            code = proc.wait()
            with self.lock:
                result = '已完成' if code==0 else ('已请求停止，请核对现场' if self.stopping else '未完成 · '+last)
                self.message = task['name']+' · '+result
                with self.lib.connect() as db:
                    db.execute('UPDATE tasks SET result=? WHERE id=? AND version=?',(result,task['id'],task['version']))
        finally:
            Path(path).unlink(missing_ok=True)
            with self.lock:
                self.proc = None

    def stop(self):
        with self.lock:
            if self.proc and self.proc.poll() is None and not self.stopping:
                self.stopping = True
                self.proc.send_signal(signal.SIGINT)


def handler(lib,live,runs):
    class Handler(BaseHTTPRequestHandler):
        def log_message(self,*args):
            pass

        def reply(self, status, data, mime='application/json'):
            if mime=='application/json':
                data=json.dumps(data,ensure_ascii=False).encode()
            self.send_response(status)
            self.send_header('Content-Type',mime)
            self.send_header('Content-Length',str(len(data)))
            self.send_header('Cache-Control','no-store')
            self.send_header('X-Content-Type-Options','nosniff')
            self.end_headers()
            self.wfile.write(data)

        def do_GET(self):
            path=self.path.split('?')[0]
            if path in ('/','/app.js','/style.css'):
                file={'/':'index.html','/app.js':'app.js','/style.css':'style.css'}[path]
                mime={'/':'text/html; charset=utf-8','/app.js':'text/javascript','/style.css':'text/css'}[path]
                return self.reply(200,(WEB/file).read_bytes(),mime)
            if path=='/api/library':
                return self.reply(200,lib.catalog())
            if path=='/api/live':
                with runs.lock:
                    return self.reply(200,dict(**live.snapshot(),enabled=runs.enabled,running=bool(runs.proc),message=runs.message))
            if path.startswith('/map/'):
                with lib.connect() as db:
                    row=db.execute('SELECT image FROM maps WHERE id=?',(path[5:],)).fetchone()
                if row and row[0]:
                    return self.reply(200,row[0],'image/png')
            self.reply(404,{'error':'资源不存在'})

        def do_POST(self):
            host=self.headers.get('Host','')
            allowed={f'{h}:{self.server.server_port}' for h in ('localhost','127.0.0.1')}
            if host not in allowed or self.headers.get('Origin')!='http://'+host:
                return self.reply(403,{'error':'仅允许本地管理页面操作'})
            try:
                size=int(self.headers.get('Content-Length',0))
                if self.headers.get_content_type()!='application/json' or not 0<size<=128000:
                    raise ValueError('请求格式或大小无效')
                data=json.loads(self.rfile.read(size))
                if self.path=='/api/save':
                    return self.reply(200,{'id':lib.save(data)})
                if self.path=='/api/start':
                    runs.start(data)
                elif self.path=='/api/stop':
                    runs.stop()
                else:
                    return self.reply(404,{'error':'资源不存在'})
                self.reply(200,{})
            except sqlite3.IntegrityError:
                self.reply(409,{'error':'这张地图已有同名任务'})
            except (KeyError,TypeError,ValueError,OverflowError,OSError) as exc:
                self.reply(400,{'error':str(exc)})
    return Handler


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--db',default=str(Path.home()/'.ros/x2_missions/library.sqlite'))
    parser.add_argument('--port',type=int,default=8786)
    parser.add_argument('--offline',action='store_true')
    parser.add_argument('--allow-run',action='store_true',help='启用网页本地路线执行')
    parser.add_argument('--import-map', nargs=4, metavar=('ID','NAME','PNG','INFO'),
                        help='从官方 PNG 和 grid_map_info.txt 导入指定地图并退出')
    args=parser.parse_args()
    lib=Library(args.db)
    if args.import_map:
        key,name,png,metadata = args.import_map
        try:
            if not (key.isdecimal() and 0 < int(key) < 2**64 and name.strip()):
                raise ValueError('地图 ID 或名称无效')
            image = Path(png).read_bytes()
            if image[:8] != bytes.fromhex('89504e470d0a1a0a') or len(image)<24:
                raise ValueError('需要官方 PNG 地图')
            width,height = struct.unpack('>II',image[16:24])
            lines = Path(metadata).read_text().replace(',',' ').splitlines()
            scale = float(lines[0])
            u,v = map(float,lines[1].split())
            if (not all(map(math.isfinite,(scale,u,v))) or scale<=0 or
                    list(map(int,lines[2].split())) != [width,height]):
                raise ValueError('地图元数据和图片不匹配')
            lib.map(str(int(key)),name)
            lib.grid(str(int(key)),dict(source='png',width=width,height=height,resolution=1/scale,
                          x=-u/scale,y=(v-height)/scale,yaw=0),image)
        except (ValueError,OSError,IndexError) as exc:
            parser.error(str(exc))
        return
    live=Live(lib)
    runs=Runs(lib,live,args.allow_run and not args.offline)
    server=ThreadingHTTPServer(('127.0.0.1',args.port),handler(lib,live,runs))
    thread=None
    try:
        if not args.offline:
            import rclpy
            from rclpy.signals import SignalHandlerOptions
            rclpy.init(signal_handler_options=SignalHandlerOptions.NO)
            thread=threading.Thread(target=live.serve)
            thread.start()
        print(f'任务管理  http://127.0.0.1:{server.server_port}',flush=True)
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        runs.stop()
        live.closed.set()
        server.server_close()
        if thread:
            thread.join()
            rclpy.try_shutdown()


if __name__=='__main__':
    main()
