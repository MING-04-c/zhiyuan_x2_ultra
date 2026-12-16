"""Nav2 stage. Keep all controller and recovery velocities off the shared /cmd_vel."""
from pathlib import Path
from tempfile import TemporaryDirectory

import yaml

from ament_index_python.packages import get_package_share_directory
from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument, IncludeLaunchDescription, OpaqueFunction, RegisterEventHandler
from launch.event_handlers import OnShutdown
from launch.launch_description_sources import PythonLaunchDescriptionSource
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import SetRemap
from nav2_common.launch import RewrittenYaml


def bringup(context):
    pkg = Path(get_package_share_directory("my_nav2_pointcloud_pkg"))
    source = pkg / "config/nav2_params.yaml"
    actions = []
    grid = Path(LaunchConfiguration("grid").perform(context))
    if (grid.parent / "zones.json").is_file():
        # Enforce edited boundaries even when live lidar sees through glass.
        config = yaml.safe_load(source.read_text())
        local = config["local_costmap"]["local_costmap"]["ros__parameters"]
        global_params = config["global_costmap"]["global_costmap"]["ros__parameters"]
        if "static_layer" not in local["plugins"]:
            local["plugins"].insert(0, "static_layer")
        local["static_layer"] = global_params["static_layer"].copy()
        tmp = TemporaryDirectory(prefix="x2-zones-")
        source = Path(tmp.name) / "nav2.yaml"
        source.write_text(yaml.safe_dump(config))
        actions.append(RegisterEventHandler(OnShutdown(
            on_shutdown=[OpaqueFunction(function=lambda context: tmp.cleanup())])))
    params = RewrittenYaml(
        source_file=str(source),
        param_rewrites={"inflation_radius": "0.50", "allow_unknown": "false", "odom_topic": LaunchConfiguration("odometry"),
                        "desired_linear_vel": "0.2", "rotate_to_heading_angular_vel": "0.35"},
        convert_types=True,
    )
    return actions + [
        SetRemap(src="/cmd_vel", dst="/x2_real/nav_cmd_vel"),
        SetRemap(src="/odom", dst=LaunchConfiguration("odometry")),
        IncludeLaunchDescription(
            PythonLaunchDescriptionSource(str(pkg / "launch/nav2_bringup.launch.py")),
            launch_arguments={"map": LaunchConfiguration("grid"), "params_file": params}.items()),
    ]


def generate_launch_description():
    return LaunchDescription([
        DeclareLaunchArgument("grid"),
        DeclareLaunchArgument("odometry", default_value="/odom"),
        OpaqueFunction(function=bringup),
    ])
