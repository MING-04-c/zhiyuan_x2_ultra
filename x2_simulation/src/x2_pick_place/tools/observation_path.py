"""Check an observation trajectory against the X2 model and visible stereo scene."""

import numpy as np
from scipy.spatial import cKDTree

from x2_pick_place.table_pose import JOINTS, ROOT, SIDES, SLICES

MODEL = ROOT / "sim_mujoco/configuration/robot/x2_urdf_v1.4/X2-Ultra-omnipicker.xml"
MARGIN = .025


class ObservationPath:
    def __init__(self, q, side, cloud, wrist_camera, grip):
        import mujoco as mj

        self.mj = mj
        self.model = model = mj.MjModel.from_xml_path(str(MODEL))
        self.data = mj.MjData(model)
        self.address = [model.joint(name).qposadr.item() for name in JOINTS]
        self.torso = model.body("torso_link").id
        self.wrist = model.body(f"{SIDES[side]}_wrist_roll_link").id
        self.wrist_camera = wrist_camera[:3, 3]
        for hand, opening in zip("LR", grip):
            self.data.joint(f"{hand}_claw_joint").qpos[0] = -opening
            self.data.joint(f"{hand}_hand_wide1_joint").qpos[0] = opening
        shoulder = model.body(f"{SIDES[side]}_shoulder_pitch_link").id
        self.moving = set()
        for body in range(1, model.nbody):
            parent = body
            while parent > 0 and parent != shoulder:
                parent = model.body_parentid[parent]
            if parent == shoulder:
                self.moving.add(body)
        use = (model.geom_group == 3) & np.isin(model.geom_bodyid, list(self.moving))
        self.geoms = np.flatnonzero(use)
        self.update(q)
        initial = self.contacts()
        bad = {pair: dist for pair, dist in initial.items() if dist < -.008}
        # Some contiguous claw parts overlap by design in the simulation model.
        self.contact_floor = bad
        if len(cloud) < 100:
            raise ValueError("双目场景有效点太少，无法检查观察路径")
        # Keep visible obstacles and remove returns already inside robot geometry.
        keep = np.ones(len(cloud), dtype=bool)
        for geom in np.flatnonzero(model.geom_group == 3):
            center, r, size = self.box(geom)
            keep &= np.any(np.abs((cloud - center) @ r) > size, axis=1)
        self.inside_robot = ~keep
        self.scene = cKDTree(cloud[keep])
        self.scene_points = cloud[keep]
        if len(self.scene_points) < 100:
            raise ValueError("可用于路径检查的外部场景点太少")

    def update(self, q):
        self.data.qpos[self.address] = q
        self.mj.mj_forward(self.model, self.data)

    def contacts(self):
        m, d = self.model, self.data
        contacts = {}
        for contact in d.contact:
            a, b = contact.geom
            if m.geom_bodyid[a] in self.moving or m.geom_bodyid[b] in self.moving:
                pair = tuple(sorted((a, b)))
                contacts[pair] = min(contacts.get(pair, 0.), contact.dist)
        return contacts

    def box(self, geom):
        m, d = self.model, self.data
        r = d.xmat[self.torso].reshape(3, 3).T
        rotation = r @ d.geom_xmat[geom].reshape(3, 3)
        center, size = m.geom_aabb[geom].reshape(2, 3)
        origin = r @ (d.geom_xpos[geom] - d.xpos[self.torso])
        return origin + rotation @ center, rotation, size

    def near_box(self, center, rotation, size):
        indices = np.asarray(self.scene.query_ball_point(center, np.linalg.norm(size + MARGIN)), dtype=int)
        local = (self.scene_points[indices] - center) @ rotation
        return indices[np.all(np.abs(local) < size + MARGIN, axis=1)]

    def check(self, start, goal, side):
        span = np.max(np.abs(start[SLICES[side]] - goal[SLICES[side]]))
        samples = max(2, int(np.ceil(span / np.radians(1))) + 1)
        for s in np.linspace(0, 1, samples):
            self.update(start + s * (goal - start))
            for pair, distance in self.contacts().items():
                # Ignore constant starting overlap between simulated assemblies.
                if distance < min(-.004, self.contact_floor.get(pair, 0.) - .004):
                    names = [self.model.body(int(self.model.geom_bodyid[g])).name for g in pair]
                    raise ValueError(f"轨迹 {s:.0%} 处模型碰撞（{' / '.join(names)}）")
            for geom in self.geoms:
                center, r, size = self.box(geom)
                points = self.near_box(center, r, size)
                if len(points):
                    name = self.model.body(int(self.model.geom_bodyid[geom])).name
                    nearest = self.scene_points[points][np.argmin(np.linalg.norm(self.scene_points[points] - center, axis=1))]
                    raise ValueError(f"轨迹 {s:.0%} 处 {name} 接近双目场景点 {nearest.round(3).tolist()}")
            # The mounted wrist camera is not part of the gripper model.
            d = self.data
            world = d.xpos[self.wrist] + d.xmat[self.wrist].reshape(3, 3) @ self.wrist_camera
            camera = d.xmat[self.torso].reshape(3, 3).T @ (world - d.xpos[self.torso])
            distance, nearest = self.scene.query(camera)
            if distance < .045:
                raise ValueError(f"轨迹 {s:.0%} 处腕相机接近双目场景点 {self.scene_points[nearest].round(3).tolist()}")
        return samples
