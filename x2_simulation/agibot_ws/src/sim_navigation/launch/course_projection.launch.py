from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node
from launch_ros.parameter_descriptions import ParameterValue


def generate_launch_description():
    min_height = ParameterValue(LaunchConfiguration('min_height'), value_type=float)
    max_height = ParameterValue(LaunchConfiguration('max_height'), value_type=float)
    return LaunchDescription([
        DeclareLaunchArgument('pcd'),
        DeclareLaunchArgument('min_height', default_value='-0.65'),
        DeclareLaunchArgument('max_height', default_value='0.50',
                              description='Maximum input point height in the saved retail map frame'),
        Node(
            package='tf2_ros',
            executable='static_transform_publisher',
            name='x2_projection_map_frame',
            arguments=['--frame-id', 'map', '--child-frame-id', 'x2_lio_map'],
        ),
        Node(
            package='pcl_ros',
            executable='pcd_to_pointcloud',
            output='screen',
            parameters=[{
                'file_name': ParameterValue(LaunchConfiguration('pcd'), value_type=str),
                'tf_frame': 'map',
                'publishing_period_ms': 1000,
            }],
        ),
        Node(
            package='octomap_server',
            executable='octomap_server_node',
            output='screen',
            parameters=[{
                'frame_id': 'map',
                'base_frame_id': 'map',
                'resolution': 0.05,
                'filter_ground_plane': True,
                'ground_filter.distance': 0.06,
                'ground_filter.plane_distance': 1.0,
                # Reject high outliers before raytracing so they cannot create free corridors.
                'point_cloud_max_z': max_height,
                'occupancy_min_z': min_height,
                'occupancy_max_z': max_height,
                'incremental_2D_projection': False,
            }],
            remappings=[('cloud_in', '/cloud_pcd')],
        ),
    ])
