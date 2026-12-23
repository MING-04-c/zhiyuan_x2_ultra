"""Interactive X2 mission library with read-only robot access."""
import argparse
from io import BytesIO
import math
from pathlib import Path
import shutil
import sqlite3
import threading
import time

from PIL import Image

from .mission_live import Live
from .mission_store import Library, inside


def display_map(lib, selected, pose, points):
    info = selected['info']
    if not info:
        print('等待地图栅格')
        return
    with lib.connect() as db:
        image = db.execute('SELECT image FROM maps WHERE id=?', (selected['id'],)).fetchone()[0]
    with Image.open(BytesIO(image)) as src:
        size = shutil.get_terminal_size()
        width = max(24, min(120, size.columns - 2))
        height = max(5, round(width * src.height / src.width / 2))
        thumb = src.convert('L').resize((width, height), Image.Resampling.BOX)
    rows = [[' ' if 106 <= thumb.getpixel((u, v)) <= 128 else
             '·' if thumb.getpixel((u, v)) > 182 else '█'
             for u in range(width)] for v in range(height)]

    def mark(x, y, char):
        if not inside(info, x, y):
            return
        dx, dy = x - info['x'], y - info['y']
        c, s = math.cos(info['yaw']), math.sin(info['yaw'])
        u = int((dx*c + dy*s) / info['resolution'] * width / info['width'])
        v = int((-dx*s + dy*c) / info['resolution'] * height / info['height'])
        rows[height-1-v][u] = char

    for index, point in enumerate(points, 1):
        mark(point['x'], point['y'], str(index) if index < 10 else '*')
    if pose:
        mark(*pose[:2], '@')
    print('· 空闲区域   █ 边界   @ 机器人   数字为路线顺序（缩略图）')
    for row in rows:
        print(''.join(row).rstrip())


def summary(lib, live, key):
    data = lib.catalog()
    state = live.snapshot()
    print('\nX2 任务管理   ｜   机器人只读')
    print(state['status'])
    maps = data['maps']
    if not maps:
        print('尚未收到地图，请按回车刷新')
        return None, [], []
    selected = next((m for m in maps if m['id'] == (key or state['map'])), maps[0])
    for index, m in enumerate(maps, 1):
        count = sum(t['map_id'] == m['id'] for t in data['tasks'])
        flag = '●' if m == selected else ' '
        print(f"{flag} {index}. {m['name']}  {m['id']}  本地路线 {count} 条")
    key = selected['id']
    info = selected['info'] or {}
    source = {'stored':'官方保存地图', 'topic':'/map 导航栅格', 'png':'导入的地图图片'}
    if info:
        print(f"{source.get(info.get('source'), '缓存地图')}  {info['width']} × {info['height']}  "
              f"{info['resolution']:.3f} 米/格")
    pose = state['pose'] if state['map'] == key else None
    if pose and info:
        print(f'定位  x={pose[0]:.2f} m  y={pose[1]:.2f} m  朝向 {pose[2]:.1f}°',
              '' if inside(info, *pose[:2]) else '【超出地图范围】')
    print('官方导览总数未获取')
    for record in data['observed']:
        if record['map_id'] == key:
            print(f"曾观测运行  {record['name']}  ID {record['id']}")
    record = state['idle_record']
    if record and record['map'] == key:
        print(f"空闲时保留的记录  {record['name']}  ID {record['id']}（待核实）")
    routes = [t for t in data['tasks'] if t['map_id'] == key]
    for index, task in enumerate(routes, 1):
        print(f"  {index}. {task['name']}  {len(task['points'])} 个点  {task['result']}")
    return selected, maps, routes


def new_route(lib, selected):
    if not selected['info']:
        raise ValueError('请先获取地图')
    name = input('本地路线名称（回车取消）> ').strip()
    if not name:
        return
    points = []
    print('依次输入 x米 y米 朝向度，例如 0.5 1.2 90。u 撤销，q 取消，回车结束录入。')
    while True:
        line = input(f'P{len(points)+1} > ').strip()
        if not line:
            break
        if line == 'q':
            return
        if line == 'u':
            if points:
                points.pop()
            continue
        try:
            x, y, angle = map(float, line.split())
        except ValueError:
            print('需要三个数字')
            continue
        if not inside(selected['info'], x, y) or not math.isfinite(angle):
            print('点位越界或角度无效')
            continue
        points.append(dict(x=x, y=y, yaw_deg=angle))
    if points:
        display_map(lib, selected, None, points)
        if input(f'保存到本地「{name}」共 {len(points)} 个点？[y/N] ').lower() == 'y':
            lib.save(dict(name=name, map_id=selected['id'], points=points))
            print('已保存到本地任务库')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--db', default=str(Path.home()/'.ros/x2_missions/library.sqlite'))
    parser.add_argument('--offline', action='store_true')
    parser.add_argument('--once', action='store_true', help='查询一次并退出')
    args = parser.parse_args()
    lib = Library(args.db)
    live = Live(lib)
    thread = None
    key = ''
    try:
        if not args.offline:
            import rclpy
            from rclpy.signals import SignalHandlerOptions
            rclpy.init(signal_handler_options=SignalHandlerOptions.NO)
            thread = threading.Thread(target=live.serve)
            thread.start()
            print('正在读取官方任务状态和地图…', flush=True)
            deadline = time.monotonic() + 6
            while time.monotonic() < deadline and thread.is_alive():
                snapshot = live.snapshot()
                if snapshot['map'] and snapshot['pose'] and any(
                        m['id'] == snapshot['map'] and m['info'] for m in lib.catalog()['maps']):
                    break
                time.sleep(.2)
        while True:
            selected, maps, tasks = summary(lib, live, key)
            if args.once:
                return
            cmd = input('\n回车 刷新 ｜ m 切换查看地图 ｜ p 地图 ｜ n 新建本地路线 ｜ 数字 查看路线 ｜ q 退出\n> ').strip()
            try:
                if cmd == 'q':
                    break
                if not selected or not cmd:
                    continue
                if cmd == 'm':
                    number = int(input('地图序号 > '))
                    if 1 <= number <= len(maps):
                        key = maps[number-1]['id']
                    else:
                        print('地图序号无效')
                elif cmd == 'n':
                    new_route(lib, selected)
                elif cmd == 'p' or cmd.isdecimal():
                    points = []
                    if cmd != 'p':
                        if not 1 <= int(cmd) <= len(tasks):
                            raise ValueError('路线序号无效')
                        points = tasks[int(cmd)-1]['points']
                    snapshot = live.snapshot()
                    pose = snapshot['pose'] if snapshot['map'] == selected['id'] else None
                    display_map(lib, selected, pose, points)
                    for index, p in enumerate(points, 1):
                        print(f"P{index}  {p['x']:.3f} m  {p['y']:.3f} m  {p['yaw_deg']:.1f}°")
            except sqlite3.IntegrityError:
                print('本地图已有同名路线')
            except ValueError as error:
                print(error)
    except (KeyboardInterrupt, EOFError):
        print()
    finally:
        live.closed.set()
        if thread:
            thread.join()
            rclpy.try_shutdown()


if __name__ == '__main__':
    main()
