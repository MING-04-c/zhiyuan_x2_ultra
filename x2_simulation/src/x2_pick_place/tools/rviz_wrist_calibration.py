#!/usr/bin/env python3
"""Publish provisional and three-point wrist camera frames for RViz review."""
import json
import math
import time
from pathlib import Path
import numpy as np

RESULT = Path('/workspace/src/x2_pick_place/calibration_result_tmp.json')
PROVISIONAL = np.array([[0., -1., 0., .145*math.cos(math.radians(25))],
                        [0., 0., 0., 0.],
                        [0., 0., 0., -.145*math.sin(math.radians(25))],
                        [0., 0., 0., 1.]])
a=math.radians(25); s=math.sin(a); c=math.cos(a)
PROVISIONAL[:3,2]=[-s,0.,-c]
PROVISIONAL[:3,1]=np.cross(PROVISIONAL[:3,2],PROVISIONAL[:3,0])

def quat(R):
    q=np.empty(4); tr=np.trace(R)
    if tr>0:
        S=math.sqrt(tr+1)*2; q[3]=.25*S; q[0]=(R[2,1]-R[1,2])/S; q[1]=(R[0,2]-R[2,0])/S; q[2]=(R[1,0]-R[0,1])/S
    elif R[0,0]>R[1,1] and R[0,0]>R[2,2]:
        S=math.sqrt(1+R[0,0]-R[1,1]-R[2,2])*2; q[3]=(R[2,1]-R[1,2])/S; q[0]=.25*S; q[1]=(R[0,1]+R[1,0])/S; q[2]=(R[0,2]+R[2,0])/S
    elif R[1,1]>R[2,2]:
        S=math.sqrt(1+R[1,1]-R[0,0]-R[2,2])*2; q[3]=(R[0,2]-R[2,0])/S; q[0]=(R[0,1]+R[1,0])/S; q[1]=.25*S; q[2]=(R[1,2]+R[2,1])/S
    else:
        S=math.sqrt(1+R[2,2]-R[0,0]-R[1,1])*2; q[3]=(R[1,0]-R[0,1])/S; q[0]=(R[0,2]+R[2,0])/S; q[1]=(R[1,2]+R[2,1])/S; q[2]=.25*S
    return q/np.linalg.norm(q)

def main():
    import rclpy
    from geometry_msgs.msg import TransformStamped, Point
    from visualization_msgs.msg import Marker, MarkerArray
    from tf2_ros import StaticTransformBroadcaster
    rclpy.init()
    node=rclpy.create_node('x2_wrist_calibration_rviz')
    result=json.loads(RESULT.read_text())
    calibrated=np.asarray(result['wrist_from_camera'],dtype=float)
    broadcaster=StaticTransformBroadcaster(node)
    tf_messages=[]
    for child,T in [('right_wrist_optical_provisional',PROVISIONAL),('right_wrist_optical_calibrated',calibrated)]:
        msg=TransformStamped(); msg.header.stamp=node.get_clock().now().to_msg(); msg.header.frame_id='right_wrist_roll_link'; msg.child_frame_id=child
        msg.transform.translation.x=float(T[0,3]); msg.transform.translation.y=float(T[1,3]); msg.transform.translation.z=float(T[2,3])
        q=quat(T[:3,:3]); msg.transform.rotation.x=float(q[0]); msg.transform.rotation.y=float(q[1]); msg.transform.rotation.z=float(q[2]); msg.transform.rotation.w=float(q[3]); tf_messages.append(msg)
    broadcaster.sendTransform(tf_messages)
    pub=node.create_publisher(MarkerArray,'/x2/wrist_calibration_axes',10)
    markers=MarkerArray()
    colors={'provisional':[(1.,.2,.1,1.),(.9,.2,.1,1.),(1.,.5,.1,1.)],'calibrated':[(.1,.4,1.,1.),(.1,1.,.3,1.),(.8,.1,1.,1.)]}
    for base,T,label in [('provisional',PROVISIONAL,'旧'),('calibrated',calibrated,'新')]:
        origin=T[:3,3];
        for i,axis in enumerate(T[:3,:3].T):
            m=Marker(); m.header.frame_id='right_wrist_roll_link'; m.ns='wrist_'+base; m.id=i; m.type=Marker.ARROW; m.action=Marker.ADD; m.scale.x=.008; m.scale.y=.016; m.scale.z=.02; m.color.r,m.color.g,m.color.b,m.color.a=colors[base][i]
            p0=Point(x=float(origin[0]),y=float(origin[1]),z=float(origin[2])); p1=Point(x=float(origin[0]+.08*axis[0]),y=float(origin[1]+.08*axis[1]),z=float(origin[2]+.08*axis[2])); m.points=[p0,p1]; markers.markers.append(m)
    while rclpy.ok():
        now=node.get_clock().now().to_msg()
        for m in markers.markers: m.header.stamp=now
        pub.publish(markers); rclpy.spin_once(node,timeout_sec=.2)
    node.destroy_node(); rclpy.shutdown()
if __name__=='__main__': main()
