from pathlib import Path

from ament_index_python.packages import get_package_share_directory
from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument, EmitEvent, LogInfo, RegisterEventHandler
from launch.events import matches_action
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import LifecycleNode, Node
from launch_ros.event_handlers import OnStateTransition
from launch_ros.events.lifecycle import ChangeState
from launch_ros.parameter_descriptions import ParameterValue
from lifecycle_msgs.msg import Transition


def generate_launch_description():
    localization = Path(get_package_share_directory('lidar_localization_ros2'))
    pcd_file = ParameterValue(LaunchConfiguration('pcd'), value_type=str)
    ndt = LifecycleNode(
        package='lidar_localization_ros2',
        executable='lidar_localization_node',
        name='lidar_localization',
        namespace='',
        output='screen',
        parameters=[str(localization / 'param/localization.yaml'), {
            'map_path': pcd_file,
            'set_initial_pose': False,
            'initial_pose_qw': 1.0,
            'enable_map_odom_tf': True,
            'use_odom_tf_prior': True,
            'odom_hold_seconds': 1.0,
            # The retail scan sees only a short section of wall and shelves.
            'ndt_resolution': 0.35,
            'voxel_leaf_size': 0.10,
            'score_threshold': 0.16,
            'scan_min_range': 0.10,
            'scan_max_range': 30.0,
        }],
        remappings=[('/cloud', '/lidar/points_rectified'), ('/map', '/x2_sim/ndt_map_input')],
    )
    return LaunchDescription([
        DeclareLaunchArgument('pcd'),
        Node(
            package='tf2_ros',
            executable='static_transform_publisher',
            name='x2_saved_map_frame',
            # The PCD is in the FAST-LIO map coordinates. Make map available
            # in RViz while NDT waits for the first pose to publish map -> odom.
            arguments=['--frame-id', 'map', '--child-frame-id', 'x2_lio_map'],
        ),
        Node(
            package='pcl_ros',
            executable='pcd_to_pointcloud',
            name='x2_saved_pointcloud',
            output='screen',
            parameters=[{
                'file_name': pcd_file,
                'tf_frame': 'map',
                'publishing_period_ms': 2000,
            }],
            # A late RViz window can display the saved map even if it missed
            # NDT's one-time initial_map publication.
            remappings=[('cloud_pcd', '/x2_sim/saved_map')],
        ),
        # Follow the upstream NDT launch: activate on the completed configuration
        # event, even if DDS is late delivering the configuration service response.
        RegisterEventHandler(OnStateTransition(
            target_lifecycle_node=ndt,
            start_state='configuring',
            goal_state='inactive',
            entities=[EmitEvent(event=ChangeState(
                lifecycle_node_matcher=matches_action(ndt),
                transition_id=Transition.TRANSITION_ACTIVATE,
            ))],
        )),
        RegisterEventHandler(OnStateTransition(
            target_lifecycle_node=ndt,
            goal_state='active',
            entities=[LogInfo(msg='NDT is active. Set the initial pose in RViz before starting Nav2.')],
        )),
        ndt,
        EmitEvent(event=ChangeState(
            lifecycle_node_matcher=matches_action(ndt),
            transition_id=Transition.TRANSITION_CONFIGURE,
        )),
    ])
