from pathlib import Path
import xml.etree.ElementTree as ET

from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument, OpaqueFunction, TimerAction
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node
from launch_ros.descriptions import ParameterValue
from ament_index_python.packages import get_package_share_directory


DEFAULT_URDF = (
    "/workspace/sim_mujoco/configuration/robot/x2_urdf_v1.4/"
    "X2-Ultra_omnipicker.urdf"
)


def create_nodes(context):
    urdf_path = Path(LaunchConfiguration("robot_urdf").perform(context)).expanduser()
    if not urdf_path.is_file():
        raise RuntimeError(f"X2 robot description not found: {urdf_path}")
    mesh_uri = (urdf_path.parent / "meshes").resolve().as_uri()
    description = urdf_path.read_text(encoding="utf-8")
    description = description.replace('filename="./meshes/', f'filename="{mesh_uri}/')

    # Enable the passive OmniPicker hinges only in the visualization model.
    robot = ET.fromstring(description)
    for side in ("L", "R"):
        for finger in ("narrow", "wide"):
            for suffix in ("2", "3", "_loop"):
                name = f"{side}_hand_{finger}{suffix}_joint"
                joint = robot.find(f"joint[@name='{name}']")
                if joint is not None and joint.get("type") == "fixed":
                    joint.set("type", "revolute")
    description = ET.tostring(robot, encoding="unicode")

    package_share = Path(get_package_share_directory("x2_data_capture"))
    return [
        TimerAction(
            period=0.0,
            actions=[
                Node(
                    package="x2_data_capture",
                    executable="joint_state_bridge",
                    name="x2_data_capture_joint_state_bridge",
                    parameters=[{"robot_description": description}],
                    output="screen",
                )
            ],
        ),
        TimerAction(
            period=1.0,
            actions=[
                Node(
                    package="x2_data_capture",
                    executable="wrist_camera_bridge",
                    name="x2_data_capture_wrist_camera_bridge",
                    output="screen",
                )
            ],
        ),
        TimerAction(
            period=2.0,
            actions=[
                Node(
                    package="robot_state_publisher",
                    executable="robot_state_publisher",
                    name="x2_data_capture_robot_state_publisher",
                    remappings=[("joint_states", "/x2_data_capture/model_joint_states")],
                    parameters=[
                        {
                            "robot_description": ParameterValue(
                                description, value_type=str
                            ),
                            "frame_prefix": "x2_view/",
                            "publish_frequency": 30.0,
                        }
                    ],
                    output="screen",
                )
            ],
        ),
        TimerAction(
            period=3.0,
            actions=[
                Node(
                    package="rviz2",
                    executable="rviz2",
                    name="x2_data_capture_rviz",
                    arguments=["-d", str(package_share / "rviz" / "review.rviz")],
                    output="screen",
                )
            ],
        ),
    ]


def generate_launch_description():
    return LaunchDescription(
        [
            DeclareLaunchArgument(
                "robot_urdf",
                default_value=DEFAULT_URDF,
                description="X2 Ultra OmniPicker URDF used by RViz.",
            ),
            OpaqueFunction(function=create_nodes),
        ]
    )
