"""Display tentative wrist mounts with the X2 gripper meshes in a local RViz session."""
import argparse
import math
import os
from pathlib import Path
import subprocess
import tempfile
import xml.etree.ElementTree as ET

from wrist_mount import wrist_from_optical

import numpy as np
import rclpy
import yaml
from geometry_msgs.msg import Point
from scipy.spatial.transform import Rotation
from visualization_msgs.msg import Marker, MarkerArray

MODEL = Path(__file__).resolve().parents[3] / "sim_mujoco/configuration/robot/x2_urdf_v1.4/X2-Ultra_omnipicker.urdf"


def transform(origin):
    t = np.eye(4)
    if origin is not None:
        t[:3, 3] = np.fromstring(origin.get("xyz", "0 0 0"), sep=" ")
        t[:3, :3] = Rotation.from_euler("xyz", np.fromstring(origin.get("rpy", "0 0 0"), sep=" ")).as_matrix()
    return t


def scene(distance, angle):
    model = ET.parse(MODEL)
    links = {link.get("name"): link for link in model.findall("link")}
    joints = model.findall("joint")
    markers = MarkerArray()

    def marker(kind, ns, position, color):
        m = Marker()
        m.header.frame_id = "mount_review"
        m.id = len(markers.markers)
        m.ns, m.type = ns, kind
        m.pose.position = Point(**dict(zip("xyz", map(float, position))))
        m.pose.orientation.w = 1.0
        m.scale.x = m.scale.y = m.scale.z = 1.0
        m.color.r, m.color.g, m.color.b, m.color.a = color
        markers.markers.append(m)
        return m

    def hand(link, pose):
        for visual in links[link].findall("visual"):
            mesh = visual.find("geometry/mesh")
            if mesh is None:
                continue
            t = pose @ transform(visual.find("origin"))
            m = marker(Marker.MESH_RESOURCE, "Hand", t[:3, 3], (.68,.7,.74,.72))
            m.mesh_resource = (MODEL.parent / mesh.get("filename")).resolve().as_uri()
            q = Rotation.from_matrix(t[:3, :3]).as_quat()
            m.pose.orientation.x, m.pose.orientation.y, m.pose.orientation.z, m.pose.orientation.w = q
        for j in joints:
            if j.find("parent").get("link") == link:
                hand(j.find("child").get("link"), pose @ transform(j.find("origin")))

    for side, y in (("left", .16), ("right", -.16)):
        pose = np.eye(4)
        pose[:3,:3] = Rotation.from_euler("y", -90, degrees=True).as_matrix()
        pose[1,3] = y
        hand(side+"_wrist_roll_link", pose)
        origin = pose[:3,3]
        joint = model.find(f"joint[@name='{side}_wrist_roll_joint']")
        roll = pose[:3, :3] @ np.fromstring(joint.find("axis").get("xyz"), sep=" ")
        roll /= np.linalg.norm(roll)
        radial = pose[:3, :3] @ np.array([0., 0., -1.])
        optical = pose @ wrist_from_optical(distance, angle)
        center = optical[:3, 3]
        optical_x, optical_y, optical_z = optical[:3, :3].T
        for ns,pos,color in (("Wrist",origin,(.2,.65,1.,1.)), ("Lens",center,(1.,.65,.05,1.))):
            m = marker(Marker.SPHERE,ns,pos,color)
            m.scale.x = m.scale.y = m.scale.z = .018
        blue = (.2, .65, 1., 1.)
        def arrow(ns, start, end, color):
            m = marker(Marker.ARROW, ns, [0,0,0], color)
            m.points = [Point(**dict(zip("xyz", map(float,p)))) for p in (start,end)]
            m.scale.x,m.scale.y,m.scale.z = .003,.009,.012

        arrow("Wrist roll +X", origin-.045*roll, origin+.09*roll, blue)
        arrow("Offset",origin,center,(1.,.7,.1,1.))
        arc = marker(Marker.LINE_STRIP, "Offset angle from wrist +X", origin, (1.,.85,.3,1.))
        arc.scale.x = .002
        for t in np.linspace(0, angle, 32):
            v = .042*(math.cos(t)*roll + math.sin(t)*radial)
            arc.points.append(Point(**dict(zip("xyz", map(float,v)))))
        for axis, direction, length, color in (
            ("X", optical_x, .045, (.23,.43,1.,1.)),
            ("Y", optical_y, .065, (.15,1.,.25,1.)),
            ("Z", optical_z, .14, (1.,.15,.12,1.)),
        ):
            tip = center + length*direction
            arrow("Camera "+axis, center, tip, color)
            label = marker(Marker.TEXT_VIEW_FACING, "Axis labels", tip+.013*direction, color)
            label.scale.z = .014
            label.text = axis if axis != "Z" else "Z (view)"
        m = marker(Marker.TEXT_VIEW_FACING,"Labels",origin+[0,0,.09],(1.,1.,1.,1.))
        m.scale.z = .016
        m.text = f"{side.upper()}   {distance*1000:g} mm / {math.degrees(angle):g} deg"
    return markers


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--distance-mm",type=float,default=145)
    parser.add_argument("--angle-deg",type=float,default=25)
    args=parser.parse_args()
    if not math.isfinite(args.distance_mm) or args.distance_mm <= 0 or not math.isfinite(args.angle_deg):
        parser.error("Expected positive distance and finite angle")
    os.environ.update(ROS_DOMAIN_ID="87", ROS_LOCALHOST_ONLY="1")
    rclpy.init()
    node=rclpy.create_node("wrist_mount_review")
    pub=node.create_publisher(MarkerArray,"/wrist_mount_review",1)
    markers=scene(args.distance_mm / 1000, math.radians(args.angle_deg))
    node.create_timer(.5, lambda: pub.publish(markers))
    config=yaml.safe_load(Path("/opt/ros/humble/share/rviz_common/default.rviz").read_text())
    manager=config["Visualization Manager"]
    manager["Global Options"]["Fixed Frame"]="mount_review"
    manager["Displays"]=[{"Class":"rviz_default_plugins/MarkerArray","Enabled":True,"Name":"Wrist mount review","Topic":{"Value":"/wrist_mount_review"},"Value":True}]
    manager["Tools"]=[{"Class":"rviz_default_plugins/Interact"},{"Class":"rviz_default_plugins/MoveCamera"}]
    manager["Views"]["Current"].update({"Distance":.68,"Pitch":.24,"Yaw":1.85,"Focal Point":{"X":.08,"Y":0,"Z":.04}})
    with tempfile.TemporaryDirectory() as tmp:
        path=Path(tmp)/"Wrist_mount_review.rviz"
        path.write_text(yaml.safe_dump(config))
        with subprocess.Popen(["rviz2","-d",str(path)]) as viewer:
            try:
                while viewer.poll() is None:
                    rclpy.spin_once(node,timeout_sec=.5)
            finally:
                if viewer.poll() is None:
                    viewer.terminate()
    node.destroy_node()
    rclpy.shutdown()


if __name__ == "__main__":
    main()
