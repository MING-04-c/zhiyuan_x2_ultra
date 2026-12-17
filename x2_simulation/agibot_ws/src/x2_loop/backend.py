"""Offline KISS-Matcher loop candidates, ICP verification and GTSAM Pose3 graph."""
import math

import numpy as np
import open3d as o3d
from scipy.spatial.transform import Rotation, Slerp


def cloud(points):
    return o3d.geometry.PointCloud(o3d.utility.Vector3dVector(points))


def transform(points, pose):
    return points @ pose[:3, :3].T + pose[:3, 3]


def angle(matrix):
    return math.degrees(Rotation.from_matrix(matrix[:3, :3]).magnitude())


def keyframes(poses):
    result = [0]
    for i, pose in enumerate(poses[1:], 1):
        delta = np.linalg.inv(poses[result[-1]]) @ pose
        if np.linalg.norm(delta[:3, 3]) >= .45 or angle(delta) >= 18:
            result.append(i)
    if result[-1] != len(poses)-1:
        result.append(len(poses)-1)
    return np.array(result)


def submap(points, poses, index):
    center = np.linalg.inv(poses[index])
    nearby = range(max(0, index-3), min(len(points), index+4))
    xyz = np.vstack([transform(points[j], center @ poses[j]) for j in nearby])
    return cloud(xyz).voxel_down_sample(.09)


def verify(source, target, prior, record):
    import kiss_matcher
    if min(len(source.points), len(target.points)) < 200:
        record["reason"] = "sparse"
        return None
    matcher = kiss_matcher.KISSMatcher(.16)
    result = matcher.estimate(np.asarray(source.points, dtype=np.float32),
                              np.asarray(target.points, dtype=np.float32))
    record["inliers"] = matcher.get_num_final_inliers()
    if record["inliers"] < 25:
        record["reason"] = "few_inliers"
        return None
    initial = np.eye(4)
    initial[:3, :3] = result.rotation
    initial[:3, 3] = np.ravel(result.translation)
    if not np.isfinite(initial).all():
        record["reason"] = "invalid"
        return None
    reg = o3d.pipelines.registration
    refined = reg.registration_icp(source, target, .17, initial,
                                   reg.TransformationEstimationPointToPoint())
    pose = refined.transformation
    reverse = reg.evaluate_registration(target, source, .17, np.linalg.inv(pose))
    overlap = min(refined.fitness, reverse.fitness)
    rmse = max(refined.inlier_rmse, reverse.inlier_rmse)
    delta = np.linalg.inv(prior) @ pose
    shift = float(np.linalg.norm(delta[:3, 3]))
    record.update(overlap=overlap, rmse_m=rmse, correction_m=shift, correction_deg=angle(delta))
    if overlap < .55 or rmse > .10 or shift > .8 or angle(delta) > 15:
        record["reason"] = "overlap_or_pose"
        return None
    record["reason"] = "accepted"
    return pose


def loops(times, poses, points, keys, attempts):
    keyposes = poses[keys]
    centers = keyposes[:, :3, 3]
    distances = np.r_[0., np.cumsum(np.linalg.norm(np.diff(centers, axis=0), axis=1))]
    # Prefer the final return to the start. Search similar headings for the 120-degree E1R.
    last = math.inf
    for j in reversed(range(1, len(keys))):
        if last-j < 3:
            continue
        candidates = np.where(((times[keys[j]]-times[keys[:j]]) >= 15e9) &
                              ((distances[j]-distances[:j]) >= 5))[0]
        if not len(candidates):
            continue
        gaps = np.linalg.norm(centers[candidates] - centers[j], axis=1)
        for k in np.argsort(gaps)[:3]:
            i = int(candidates[k])
            prior = np.linalg.inv(keyposes[i]) @ keyposes[j]
            if gaps[k] > 1.5 or angle(prior) > 35 or keys[j]-keys[i] < 10:
                continue
            record = {"from": int(keys[i]), "to": int(keys[j])}
            attempts.append(record)
            pose = verify(submap(points, poses, keys[j]), submap(points, poses, keys[i]), prior, record)
            if pose is not None:
                print(f"回环通过 {keys[i]} → {keys[j]}，双向重叠 {record['overlap']:.0%}")
                last = j
                yield i, j, pose
            break


def optimize(times, poses, points, report):
    import gtsam as gt
    keys = keyframes(poses)
    report.update(keyframes=len(keys), attempts=[])
    edges = list(loops(times, poses, points, keys, report["attempts"]))
    report["accepted"] = len(edges)
    if not edges:
        return None

    graph = gt.NonlinearFactorGraph()
    initial = gt.Values()
    noise = gt.noiseModel
    anchor = noise.Isotropic.Sigma(6, 1e-5)
    graph.add(gt.PriorFactorPose3(0, gt.Pose3(poses[0]), anchor))
    odom = noise.Diagonal.Sigmas(np.array([.009]*3 + [.025]*3))
    for i, p in enumerate(poses[keys]):
        initial.insert(i, gt.Pose3(p))
        if i:
            relative = np.linalg.inv(poses[keys[i-1]]) @ p
            graph.add(gt.BetweenFactorPose3(i-1, i, gt.Pose3(relative), odom))
    robust = noise.Robust.Create(noise.mEstimator.Huber.Create(1.5),
                                 noise.Diagonal.Sigmas(np.array([.018]*3 + [.05]*3)))
    for i, j, pose in edges:
        graph.add(gt.BetweenFactorPose3(i, j, gt.Pose3(pose), robust))
    result = gt.LevenbergMarquardtOptimizer(graph, initial).optimize()
    report["graph_error"] = [graph.error(initial), graph.error(result)]
    corrected = np.stack([result.atPose3(i).matrix() for i in range(len(keys))])
    corrections = corrected @ np.linalg.inv(poses[keys])
    if not np.isfinite(corrected).all() or graph.error(result) > graph.error(initial) + 1e-6:
        raise RuntimeError("位姿图未收敛")
    # Interpolate only the world-frame corrections, preserving the gait between keys.
    t = (times-times[0]) / 1e9
    offsets = np.tile(np.eye(4), (len(t), 1, 1))
    rotations = Rotation.from_matrix(corrections[:, :3, :3])
    offsets[:, :3, :3] = Slerp(t[keys], rotations)(t).as_matrix()
    for axis in range(3):
        offsets[:, axis, 3] = np.interp(t, t[keys], corrections[:, axis, 3])
    return offsets @ poses
