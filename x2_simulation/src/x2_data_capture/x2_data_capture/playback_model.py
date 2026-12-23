"""Local forward kinematics for playback. Never step or control the robot."""

import math
from pathlib import Path
import xml.etree.ElementTree as ET

import mujoco as mj

from .joint_state_bridge import finger_angles

MODEL = Path("/workspace/sim_mujoco/configuration/robot/x2_urdf_v1.4/X2-Ultra-omnipicker.xml")


def load_model():
    xml = ET.parse(MODEL).getroot()
    xml.find("compiler").set("meshdir", str(MODEL.parent / "meshes"))
    for side in ("L", "R"):
        for finger in ("narrow", "wide"):
            for suffix in ("2", "3", "_loop"):
                name = f"{side}_hand_{finger}{suffix}"
                link = xml.find(f".//body[@name='{name}_Link']")
                ET.SubElement(link, "joint", name=name + "_joint", axis="0 0 -1")
    return mj.MjModel.from_xml_string(ET.tostring(xml, encoding="unicode"))


class RobotView:
    def __init__(self, model):
        self.model = model
        self.data = mj.MjData(model)
        self.renderer = mj.Renderer(model, height=480, width=448)
        self.camera = mj.MjvCamera()
        self.camera.lookat[:] = [0, 0, 0.79]
        self.camera.azimuth = 163
        self.camera.elevation = -9
        self.camera.distance = 2.15
        self.options = mj.MjvOption()
        self.options.geomgroup[3:] = 0
        self.options.sitegroup[:] = 0
        self.addresses = {model.joint(i).name: model.jnt_qposadr[i]
                          for i in range(model.njnt) if model.jnt_type[i] == mj.mjtJoint.mjJNT_HINGE}

    def render(self, positions):
        self.data.qpos[:] = self.model.qpos0
        for name, value in positions.items():
            if name in self.addresses and math.isfinite(value):
                self.data.qpos[self.addresses[name]] = value
        for side in ("L", "R"):
            opening = -self.data.joint(f"{side}_claw_joint").qpos[0]
            self.data.joint(f"{side}_hand_wide1_joint").qpos[0] = opening
            angles = finger_angles(opening)
            for finger, sign in (("narrow", 1), ("wide", -1)):
                for suffix, angle in zip(("2", "3", "_loop"), angles):
                    self.data.joint(f"{side}_hand_{finger}{suffix}_joint").qpos[0] = sign * angle
        mj.mj_forward(self.model, self.data)
        self.renderer.update_scene(self.data, camera=self.camera, scene_option=self.options)
        return self.renderer.render()
