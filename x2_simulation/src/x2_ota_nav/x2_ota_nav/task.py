"""Read official state or run an explicitly configured local waypoint route."""
import argparse
from pathlib import Path
import time

import yaml


def route(path, name):
    data = yaml.safe_load(Path(path).read_text())
    if not isinstance(data, dict) or type(data.get('map_id')) is not int or not 0 < data['map_id'] < 2**64:
        raise ValueError('请配置有效的地图 ID')
    routes = data.get('routes')
    if not isinstance(routes, dict) or name not in routes:
        raise ValueError(f'未配置本地路线 {name}。官方预设导览启动协议尚未接入。')
    points = routes[name]
    if not isinstance(points, list) or not points or not all(isinstance(p, str) and p.strip() for p in points):
        raise ValueError('路线须为非空工位名称列表')
    return data, points


def read_status():
    import rclpy
    from aimdk_msgs.msg import TaskMasterState
    from rclpy.qos import qos_profile_sensor_data
    from .status import status

    rclpy.init()
    node = rclpy.create_node('x2_read_task')
    try:
        messages = []
        node.create_subscription(TaskMasterState, '/task_master/state', messages.append,
                                 qos_profile_sensor_data)
        deadline = time.monotonic() + 5
        while not messages and time.monotonic() < deadline:
            rclpy.spin_once(node, timeout_sec=.2)
        if not messages:
            raise RuntimeError('5 秒内未收到任务状态')
        print(status(messages[-1]))
        return 0
    finally:
        node.destroy_node()
        rclpy.try_shutdown()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    commands.add_parser('status', help='只读查询官方任务')
    start = commands.add_parser('start', help='本地工位路线，默认仅预览，无法启动官方预设')
    start.add_argument('name')
    start.add_argument('--config', help='包含 stations 和 routes 的 YAML')
    start.add_argument('--execute', action='store_true', help='向真机发送本地路线')
    args = parser.parse_args()
    try:
        if args.command == 'status':
            return read_status()
        if not args.config:
            parser.error('尚无官方预设启动协议。仅支持 --config 指定本地工位路线。未发送任务。')
        data, points = route(args.config, args.name)
        from .client import Navigator, pose_request, format_pose
        requests = [pose_request(data, p) for p in points]
        print(f"本地路线 {args.name}  map_id={data['map_id']}")
        for point, req in zip(points, requests):
            print(point, format_pose(req.target_pose.pose), req.max_forward_speed, 'm/s')
        if not args.execute:
            print('仅预览，未下发')
            return 0

        import rclpy
        from rclpy.signals import SignalHandlerOptions
        rclpy.init(signal_handler_options=SignalHandlerOptions.NO)
        node = Navigator()
        try:
            for index, (point, req) in enumerate(zip(points, requests), 1):
                print(f'前往 {point} · 第 {index}/{len(points)} 个点位', flush=True)
                result = node.navigate(req)
                print(point, result)
                if result != 'FINISHED':
                    return 1
            return 0
        finally:
            node.destroy_node()
            rclpy.try_shutdown()
    except (OSError, RuntimeError, ValueError, KeyError, TypeError, OverflowError, yaml.YAMLError) as exc:
        parser.exit(1, f'任务命令终止：{exc}\n')
