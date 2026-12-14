from pathlib import Path

from ament_index_python.packages import get_package_share_directory
from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument, IncludeLaunchDescription
from launch.launch_description_sources import PythonLaunchDescriptionSource
from launch.substitutions import LaunchConfiguration
from nav2_common.launch import RewrittenYaml


def generate_launch_description():
    official = Path(get_package_share_directory('my_nav2_pointcloud_pkg'))
    params = RewrittenYaml(
        source_file=str(official / 'config/nav2_params.yaml'),
        param_rewrites={
            # The X2 may rotate in place before taking its first step.
            'controller_server.ros__parameters.progress_checker.plugin': 'nav2_controller::PoseProgressChecker',
            'controller_server.ros__parameters.progress_checker.movement_time_allowance': '15.0',
            'planner_server.ros__parameters.GridBased.allow_unknown': LaunchConfiguration('allow_unknown'),
            'min_obstacle_height': '0.04',
            'global_costmap.global_costmap.ros__parameters.obstacle_layer.points.min_obstacle_height':
                LaunchConfiguration('min_height'),
            'global_costmap.global_costmap.ros__parameters.obstacle_layer.points.topic':
                LaunchConfiguration('obstacle_topic'),
            'local_costmap.local_costmap.ros__parameters.obstacle_layer.points.topic':
                LaunchConfiguration('obstacle_topic'),
            'global_costmap.global_costmap.ros__parameters.inflation_layer.inflation_radius':
                LaunchConfiguration('global_inflation_radius'),
            'desired_linear_vel': '0.25',
            'rotate_to_heading_angular_vel': '0.8',
            'max_rotational_vel': '0.5',
        },
        convert_types=True,
    )
    return LaunchDescription([
        DeclareLaunchArgument('map'),
        DeclareLaunchArgument('min_height', default_value='0.04'),
        DeclareLaunchArgument('obstacle_topic', default_value='/lidar/points_rectified'),
        DeclareLaunchArgument('global_inflation_radius', default_value='0.10'),
        DeclareLaunchArgument('allow_unknown', default_value='true'),
        IncludeLaunchDescription(
            PythonLaunchDescriptionSource(str(official / 'launch/nav2_bringup.launch.py')),
            launch_arguments={
                'map': LaunchConfiguration('map'),
                'params_file': params,
            }.items(),
        ),
    ])
