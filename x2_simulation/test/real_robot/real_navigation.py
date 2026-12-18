#!/usr/bin/env python3
"""Launch the vendor X2 navigation example (README sections 9–10, mode A)."""
import argparse
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
from time import monotonic

import yaml

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
WS = ROOT / "official_nav"


def main():
    parser = argparse.ArgumentParser(description="智元 X2 官方模式 A，默认不启动速度桥")
    parser.add_argument("map", help="agibot_ws/maps 下的地图目录名")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--check", action="store_true", help="只检查地图文件")
    modes.add_argument("--localize", action="store_true", help="定位和底图，不启动控制器")
    modes.add_argument("--walk", "--auto-walk", action="store_true", help="接入官方速度桥，目标可触发真机运动")
    args = parser.parse_args()
    directory = ROOT / "agibot_ws/maps" / args.map
    grid, cloud = directory / "projected_map.yaml", directory / "map_merged.pcd"
    for path in (cloud, grid):
        if not path.is_file():
            parser.error(f"缺少 {path}")
    image = directory / yaml.safe_load(grid.read_text())["image"]
    if not image.is_file():
        parser.error(f"缺少 {image}")
    if args.check:
        print(cloud, grid, image, sep="\n")
        return
    if os.environ.get("X2_VENDOR_WS") != str(WS):
        os.environ.update(X2_VENDOR_WS=str(WS), ROS_DOMAIN_ID="0", ROS_LOCALHOST_ONLY="0",
                          RMW_IMPLEMENTATION="rmw_fastrtps_cpp")
        os.execvp("bash", ["bash", "-ec", 'source /opt/ros/humble/setup.bash; '
                   'source "$X2_VENDOR_WS/install/local_setup.bash"; exec python3 -u "$@"',
                   "x2", __file__, *sys.argv[1:]])

    from launch import LaunchDescription, LaunchService
    from launch.actions import IncludeLaunchDescription, OpaqueFunction, TimerAction
    from launch.launch_description_sources import PythonLaunchDescriptionSource
    from launch_ros.actions import Node, SetRemap
    from launch_ros.ros_adapters import get_ros_node
    from lifecycle_msgs.msg import State
    from lifecycle_msgs.srv import GetState
    from std_srvs.srv import Trigger

    class StaggeredNav2Source(PythonLaunchDescriptionSource):
        def _get_launch_description(self, location):
            description = super()._get_launch_description(location)
            actions = []
            delay = 1.0
            for action in description.entities:
                if isinstance(action, Node):
                    actions.append(TimerAction(period=delay, actions=[action]))
                    delay += 1.0
                else:
                    actions.append(action)
            return LaunchDescription(actions)

    def after_service(service_type, name, message, actions, accept=None):
        """Wait for discovery, then optionally query readiness through a read-only service."""
        def start(context):
            node = get_ros_node(context)
            client = node.create_client(service_type, name)
            pending = None
            deadline = 0.0
            next_notice = 0.0

            def poll(context):
                nonlocal pending, deadline, next_notice
                now = monotonic()
                if client.service_is_ready():
                    if accept is None:
                        node.destroy_client(client)
                        return actions
                    if pending is not None and pending.done():
                        reply = pending.result()
                        pending = None
                        if reply is not None and accept(reply):
                            node.destroy_client(client)
                            return actions
                    if pending is not None and now >= deadline:
                        client.remove_pending_request(pending)
                        pending = None
                    if pending is None:
                        pending = client.call_async(service_type.Request())
                        deadline = now + 5.0
                if now >= next_notice:
                    print(message)
                    next_notice = now + 10.0
                return [TimerAction(period=1.0, actions=[OpaqueFunction(function=poll)])]

            return poll(context)

        return OpaqueFunction(function=start)

    def lifecycle_manager(name, managed_node):
        return Node(package="nav2_lifecycle_manager", executable="lifecycle_manager",
                    name=name, output="screen",
                    parameters=[{"autostart": True, "node_names": [managed_node]}])

    with TemporaryDirectory(prefix="x2-official-") as tmp:
        config = yaml.safe_load((WS / "src/lidar_localization_ros2/param/localization.yaml").read_text())
        config["/**"]["ros__parameters"].update(map_path=str(cloud), set_initial_pose=False,
                                                initial_pose_qw=1.0, enable_map_odom_tf=False)
        params = Path(tmp) / "localization.yaml"
        params.write_text(yaml.safe_dump(config))
        # Keep the vendor's static lidar TF separate from the robot's torso TF.
        nodes = [SetRemap(src="/"+name, dst="/x2_official/"+name)
                 for name in ("tf", "tf_static", "goal_pose", "cmd_vel")]
        nodes += [
            SetRemap(src="/odom", dst="/aima/mc/leg_odometry"),
            SetRemap(src="lidar_localization:/map", dst="/x2_official/pcd_input"),
            SetRemap(src="/map", dst="/x2_official/map"),
            SetRemap(src="/map_updates", dst="/x2_official/map_updates"),
        ]
        localization = [
            Node(package="py_examples", executable="pcl_rectifier"),
            Node(package="tf2_ros", executable="static_transform_publisher",
                 arguments=["--frame-id", "map", "--child-frame-id", "odom"]),
            Node(package="tf2_ros", executable="static_transform_publisher", name="lidar_tf",
                 arguments=["--frame-id", "base_link", "--child-frame-id", "lidar_chest_front"]),
            Node(package="lidar_localization_ros2", executable="lidar_localization_node",
                 name="lidar_localization", parameters=[str(params)],
                 remappings=[("/cloud", "/lidar/points_rectified")], output="screen"),
            lifecycle_manager("lifecycle_manager_localization", "lidar_localization"),
        ]
        nodes += [TimerAction(period=float(index), actions=[node])
                  for index, node in enumerate(localization)]
        after_localization = [
            Node(package="rviz2", executable="rviz2", arguments=["-d", str(HERE / "config/x2_grid.rviz")])
        ]
        if args.localize:
            after_localization += [
                TimerAction(period=1.0, actions=[
                    Node(package="nav2_map_server", executable="map_server",
                         name="map_server", parameters=[{"yaml_filename": str(grid)}]),
                ]),
                TimerAction(period=2.0, actions=[
                    lifecycle_manager("lifecycle_manager_map", "map_server"),
                ]),
            ]
        else:
            nav2_launch = (WS / "install/my_nav2_pointcloud_pkg/share/my_nav2_pointcloud_pkg"
                           / "launch/nav2_bringup.launch.py")
            after_localization.append(IncludeLaunchDescription(
                StaggeredNav2Source(str(nav2_launch)), launch_arguments={"map": str(grid)}.items()))
        if args.walk:
            from aimdk_msgs.srv import SetMcInputSource

            def bridge_exit(context):
                if not context.is_shutdown:
                    print("官方速度桥已退出。请查看上方 AimDK 日志。")

            # Low-speed example from the vendor README, section 10.3.
            bridge = Node(package="my_nav2_pointcloud_pkg", executable="cmd_to_aimavel",
                          output="screen", on_exit=[OpaqueFunction(function=bridge_exit)],
                          parameters=[{
                              "forward_scale": 0.5, "lateral_scale": 0.5, "angular_scale": 0.5,
                              "max_forward_speed": 0.20, "min_forward_speed": 0.05,
                              "max_lateral_speed": 0.10, "min_lateral_speed": 0.05,
                              "max_angular_speed": 0.35, "min_angular_speed": 0.05}])
            start_bridge = after_service(
                SetMcInputSource, "/aimdk_5Fmsgs/srv/SetMcInputSource",
                "Nav2 已激活，等待机器人提供 SetMcInputSource 服务。", [bridge])
            after_localization.append(after_service(
                Trigger, "/lifecycle_manager_navigation/is_active",
                "等待 Nav2 激活。底图出现后，请先在 RViz 设置初始位姿。",
                [start_bridge], accept=lambda response: response.success))
            print("真机模式。请等官方速度桥输出注册成功和 Bridge is running 后再点目标。Ctrl+C 退出。")
        else:
            print("未启动速度桥。")
        nodes.append(TimerAction(period=5.0, actions=[
            after_service(GetState, "/lidar_localization/get_state",
                          "等待官方 NDT 激活。", after_localization,
                          accept=lambda response: response.current_state.id == State.PRIMARY_STATE_ACTIVE),
        ]))
        print("在 RViz 用 2D Pose Estimate 指定实际位置和朝向。")
        service = LaunchService(argv=[])
        service.include_launch_description(LaunchDescription(nodes))
        return service.run()


if __name__ == "__main__":
    sys.exit(main())
