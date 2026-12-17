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
from launch_ros.actions import Node, SetRemap
from nav2_common.launch import RewrittenYaml


def bringup(context):
    pkg = Path(get_package_share_directory("my_nav2_pointcloud_pkg"))
    source = pkg / "config/nav2_params.yaml"
    actions = []
    grid = Path(LaunchConfiguration("grid").perform(context))
    planning = grid.parent / "planning.yaml"
    if (grid.parent / "zones.json").is_file():
        # Enforce edited boundaries even when live lidar sees through glass.
        config = yaml.safe_load(source.read_text())
        local = config["local_costmap"]["local_costmap"]["ros__parameters"]
        global_params = config["global_costmap"]["global_costmap"]["ros__parameters"]
        # The global path is stamped on the PC, but odom and scan TF use robot time.
        # Keep the rolling window in path coordinates for annotated real maps.
        local["global_frame"] = "map"
        local["rolling_window"] = True
        if planning.is_file():
            grid = planning
            global_params["trinary_costmap"] = False
            global_params["static_layer"]["trinary_costmap"] = False
            local["trinary_costmap"] = False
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
                        "desired_linear_vel": "0.15", "rotate_to_heading_angular_vel": "0.18"},
        convert_types=True,
    )
    if LaunchConfiguration("preview_only").perform(context) == "true":
        # No controller, recovery, BT or waypoint actions in path preview.
        return actions + [
            SetRemap(src="/map", dst="/x2_real/nav_map"),
            SetRemap(src="/map_updates", dst="/x2_real/nav_map_updates"),
            Node(package="nav2_map_server", executable="map_server", name="map_server",
                 output="screen", parameters=[params, {"yaml_filename": str(grid)}]),
            Node(package="nav2_planner", executable="planner_server", name="planner_server",
                 output="screen", parameters=[params]),
            Node(package="nav2_lifecycle_manager", executable="lifecycle_manager",
                 name="lifecycle_manager_navigation", output="screen",
                 parameters=[{"autostart": True, "node_names": ["map_server", "planner_server"]}]),
        ]
    return actions + [
        # The monitor submits RViz goals via the action API and can cancel its own goal.
        SetRemap(src="/goal_pose", dst="/x2_real/nav2_direct_goal"),
        SetRemap(src="/map", dst="/x2_real/nav_map"),
        SetRemap(src="/map_updates", dst="/x2_real/nav_map_updates"),
        SetRemap(src="behavior_server:/cmd_vel", dst="/x2_real/recovery_cmd_vel"),
        SetRemap(src="/cmd_vel", dst="/x2_real/nav_cmd_vel"),
        SetRemap(src="/odom", dst=LaunchConfiguration("odometry")),
        IncludeLaunchDescription(
            PythonLaunchDescriptionSource(str(pkg / "launch/nav2_bringup.launch.py")),
            launch_arguments={"map": str(grid), "params_file": params}.items()),
    ]


def generate_launch_description():
    return LaunchDescription([
        DeclareLaunchArgument("grid"),
        DeclareLaunchArgument("preview_only", default_value="false", choices=["true", "false"]),
        DeclareLaunchArgument("odometry", default_value="/odom"),
        OpaqueFunction(function=bringup),
    ])
