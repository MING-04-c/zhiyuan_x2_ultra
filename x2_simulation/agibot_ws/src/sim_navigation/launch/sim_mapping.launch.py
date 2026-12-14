from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument
from launch.conditions import IfCondition, UnlessCondition
from launch.substitutions import LaunchConfiguration, PathJoinSubstitution
from launch_ros.actions import Node
from launch_ros.parameter_descriptions import ParameterValue
from launch_ros.substitutions import FindPackageShare


def generate_launch_description():
    save_pcd = LaunchConfiguration('save_pcd')
    pcd_directory = LaunchConfiguration('pcd_directory')
    return LaunchDescription([
        DeclareLaunchArgument('save_pcd', default_value='false'),
        DeclareLaunchArgument('pcd_directory', default_value='.'),
        DeclareLaunchArgument('start_rviz', default_value='false', description='Show the FAST-LIO scans and trajectory'),
        Node(
            package='rviz2',
            executable='rviz2',
            name='x2_mapping_rviz',
            output='screen',
            arguments=['-d', PathJoinSubstitution([
                FindPackageShare('sim_navigation'), 'rviz', 'course_mapping.rviz',
            ])],
            condition=IfCondition(LaunchConfiguration('start_rviz')),
        ),
        Node(
            package='tf2_ros',
            executable='static_transform_publisher',
            arguments=['--frame-id', 'map', '--child-frame-id', 'x2_lio_map'],
            condition=IfCondition(save_pcd),
        ),
        Node(
            package='octomap_server',
            executable='octomap_server_node',
            output='screen',
            condition=UnlessCondition(save_pcd),
            parameters=[{
                'frame_id': 'map',
                'resolution': 0.05,
                'sensor_model.max_range': 30.0,
                'point_cloud_min_z': 0.04,
                'point_cloud_max_z': 1.50,
                'occupancy_min_z': 0.04,
                'occupancy_max_z': 1.50,
                'incremental_2D_projection': False,
            }],
            remappings=[('cloud_in', '/lidar/points_rectified')],
        ),
        Node(
            package='spark_fast_lio',
            executable='spark_lio_mapping',
            namespace='x2_sim_lio',
            name='lio_mapping',
            output='screen',
            parameters=[{
                # Keep the LIO estimates separate from the MuJoCo pose used for the 2D map.
                'common.map_frame': 'x2_lio_map',
                'common.lidar_frame': 'x2_lio_lidar',
                'common.imu_frame': 'x2_lio_imu',
                'common.base_frame': 'x2_lio_lidar',
                'common.visualization_frame': 'imu',
                'preprocess.lidar_type': 2,
                'preprocess.scan_line': 128,
                'preprocess.scan_rate': 10,
                'preprocess.timestamp_unit': 0,
                'preprocess.blind': 0.10,
                'preprocess.blind_for_human_pilots': 0.10,
                'filter_size_map': 0.15,
                'mapping.fov_degree': 120.0,
                'mapping.det_range': 30.0,
                'mapping.extrinsic_est_en': False,
                'mapping.stationary_odom_topic': '/x2_sim/lidar_motion',
                # The bridge expresses the virtual IMU at the rectified LiDAR origin.
                'mapping.extrinsic_T': [0.0, 0.0, 0.0],
                'mapping.extrinsic_R': [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
                'gravity_alignment.enable_gravity_alignment': False,
                'publish.scan_publish_en': True,
                'publish.dense_publish_en': True,
                'pcd_save.pcd_save_en': ParameterValue(save_pcd, value_type=bool),
                'pcd_save.interval': 50,
                'pcd_save.directory': ParameterValue(pcd_directory, value_type=str),
            }],
            remappings=[('lidar', '/x2_sim/lio/points'), ('imu', '/imu/rectified')],
        ),
    ])
