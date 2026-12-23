"""Local route library. Keep uint64 robot identifiers as decimal text."""
from contextlib import contextmanager
import json
import math
from pathlib import Path
import sqlite3
import struct
import time
import zlib


def grid_png(width, height, cells):
    """Encode occupancy rows in image order (top row first)."""
    if min(width, height) < 1 or width * height != len(cells):
        raise ValueError('地图尺寸无效')
    shades = bytes(238 if n == 0 else 118 if n > 100 else round(238 - 2.15*n)
                   for n in range(256))
    raw = bytes(cells).translate(shades)
    scan = b''.join(b'\0' + raw[i:i+width] for i in range(len(raw)-width, -1, -width))
    def chunk(tag, data):
        return struct.pack('>I', len(data)) + tag + data + struct.pack('>I', zlib.crc32(tag+data))
    return (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', width, height, 8, 0, 0, 0, 0))
            + chunk(b'IDAT', zlib.compress(scan)) + chunk(b'IEND', b''))


def inside(info, x, y):
    dx, dy = x-info['x'], y-info['y']
    c, s = math.cos(info['yaw']), math.sin(info['yaw'])
    return (0 <= dx*c+dy*s < info['width']*info['resolution'] and
            0 <= -dx*s+dy*c < info['height']*info['resolution'])


class Library:
    def __init__(self, path):
        self.path = Path(path)
        self.path.parent.mkdir(parents=True, exist_ok=True)
        with self.connect() as db:
            db.executescript("""
            CREATE TABLE IF NOT EXISTS maps(id TEXT PRIMARY KEY, name TEXT, info TEXT, image BLOB, generation INTEGER DEFAULT 0);
            CREATE TABLE IF NOT EXISTS tasks(id INTEGER PRIMARY KEY, map_id TEXT REFERENCES maps(id), name TEXT,
              points TEXT, version INTEGER, result TEXT DEFAULT '', UNIQUE(map_id,name));
            CREATE TABLE IF NOT EXISTS observed(id TEXT, map_id TEXT, name TEXT, seen INTEGER, PRIMARY KEY(map_id,id));
            """)

    @contextmanager
    def connect(self):
        db = sqlite3.connect(self.path, timeout=5)
        db.row_factory = sqlite3.Row
        try:
            with db:
                db.execute('PRAGMA foreign_keys=ON')
                yield db
        finally:
            db.close()

    def map(self, key, name):
        with self.connect() as db:
            db.execute("""INSERT INTO maps(id,name) VALUES(?,?) ON CONFLICT(id)
                DO UPDATE SET name=excluded.name WHERE maps.name!=excluded.name""", (key,name))

    def grid(self, key, info, image):
        with self.connect() as db:
            db.execute('BEGIN IMMEDIATE')
            row = db.execute('SELECT info FROM maps WHERE id=?', (key,)).fetchone()
            if row and row['info']:
                old = json.loads(row['info'])
                priority = {'topic': 0, 'stored': 1, 'png': 2}
                if priority.get(old.get('source'), 0) > priority.get(info.get('source'), 0):
                    return
            db.execute("""UPDATE maps SET info=?,image=?,generation=generation+1
              WHERE id=? AND (image IS NOT ? OR info IS NOT ?)""",
                       (json.dumps(info),image,key,image,json.dumps(info)))

    def observe(self, key, task, name):
        with self.connect() as db:
            db.execute('INSERT OR REPLACE INTO observed VALUES(?,?,?,?)',(task,key,name,int(time.time())))

    def catalog(self):
        with self.connect() as db:
            maps = [dict(m) for m in db.execute('SELECT id,name,info,generation FROM maps ORDER BY name')]
            for m in maps:
                m['info'] = json.loads(m['info']) if m['info'] else None
            tasks = [dict(t) for t in db.execute('SELECT * FROM tasks ORDER BY name')]
            for t in tasks:
                t['points'] = json.loads(t['points'])
            return dict(maps=maps, tasks=tasks, observed=[dict(r) for r in db.execute('SELECT * FROM observed ORDER BY name')])

    def save(self, data):
        name, key, points = data['name'], data['map_id'], data['points']
        if not isinstance(name,str) or not 1 <= len(name.strip()) <= 100:
            raise ValueError('请填写 1–100 字的任务名')
        if not isinstance(points,list) or not 1 <= len(points) <= 256:
            raise ValueError('路线需要 1–256 个点位')
        for p in points:
            if not isinstance(p,dict) or any(type(p.get(k)) not in (float,int) or not math.isfinite(p[k])
                                             for k in ('x','y','yaw_deg')):
                raise ValueError('点位坐标或朝向无效')
            speech, wait = p.get('speech', ''), p.get('wait_s', 0)
            if not isinstance(speech, str) or len(speech) > 500 or type(wait) is not int or not 0 <= wait <= 600:
                raise ValueError('讲解限 500 字，停留时间限 0 到 600 秒')
        payload = json.dumps([{k:p[k] for k in ('x','y','yaw_deg','speech','wait_s') if k in p}
                              for p in points])
        with self.connect() as db:
            m = db.execute('SELECT info FROM maps WHERE id=?',(key,)).fetchone()
            if not m or not m['info']:
                raise ValueError('当前地图缺少栅格')
            info = json.loads(m['info'])
            for p in points:
                if not inside(info,p['x'],p['y']):
                    raise ValueError('点位超出地图范围')
            if data.get('id') is None:
                return db.execute('INSERT INTO tasks(map_id,name,points,version) VALUES(?,?,?,1)',
                                  (key,name.strip(),payload)).lastrowid
            updated = db.execute("""UPDATE tasks SET name=?,points=?,version=version+1 WHERE id=? AND map_id=? AND version=?""",
                                 (name.strip(),payload,data['id'],key,data['version']))
            if not updated.rowcount:
                raise ValueError('任务版本已更新，请刷新后重试')
            return data['id']
