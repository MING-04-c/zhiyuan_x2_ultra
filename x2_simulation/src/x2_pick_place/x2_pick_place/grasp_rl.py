"""Offline X2 grasp experiment. No ROS publishers or hardware drivers."""

import argparse
import json
from pathlib import Path

from .sim_pick import build_model, cv2, execute, mj, np, red_target

# Every action adjusts the original GG-CNN point toward the latest depth centroid.
GAINS = (0.0, 0.5, 1.0, 1.25)
TRAIN = [
    (-45, 35),
    (-35, 0),
    (-25, -30),
    (-15, 22),
    (-8, 0),
    (0, -38),
    (5, 37),
    (12, 0),
    (18, -26),
    (27, 28),
    (38, 0),
    (48, -36),
]
TEST = [
    (-49, 0),
    (-42, 40),
    (-30, 17),
    (-12, -32),
    (3, 0),
    (10, 39),
    (24, -19),
    (35, -39),
    (44, 0),
]


def reset(model, offset):
    data = mj.MjData(model)
    data.joint(model.body("snack").jntadr[0]).qpos[1] += offset / 1000
    mj.mj_forward(model, data)
    return data


def observe(model, renderer, net, offset, save):
    data = reset(model, offset)
    opts = mj.MjvOption()
    opts.geomgroup[3:] = 0
    renderer.update_scene(data, camera="top", scene_option=opts)
    depth = renderer.render()[90:390, 170:470].copy()
    # Known tray plane 0.49 m from camera. Only one upright box on the tray.
    mask = np.isfinite(depth) & (depth > 0.30) & (depth < 0.46)
    n, labels, stats, centers = cv2.connectedComponentsWithStats(mask.astype("uint8"))
    if n < 2 or stats[1:, 4].max() < 100:
        raise RuntimeError("No foreground on tray")
    idx = 1 + np.argmax(stats[1:, 4])
    region = labels == idx
    z = np.median(depth[region])
    camera = data.camera("top")
    f = 240 / np.tan(np.deg2rad(model.camera("top").fovy[0]) / 2)

    def project(u, v):
        xyz = camera.xpos + camera.xmat.reshape(3, 3) @ np.array(
            [(u - 149.5) * z / f, (149.5 - v) * z / f, -z]
        )
        xyz[2] = (xyz[2] + 0.89) / 2
        return xyz

    center = project(*centers[idx])
    if net is None:
        np.savez_compressed(save, depth=depth)
        return center
    cropped = np.where(region, depth, np.float32(0.49))
    net.setInput((cropped - cropped.mean())[None, None])
    quality = cv2.GaussianBlur(net.forward().reshape(300, 300), (0, 0), 2)
    v, u = np.unravel_index(np.argmax(np.where(region, quality, -np.inf)), region.shape)
    np.savez_compressed(save, depth=depth, quality=quality, pixel=[u, v])
    renderer.disable_depth_rendering()
    rgb = renderer.render()
    renderer.enable_depth_rendering()
    return project(u, v), red_target(model, data, rgb, renderer.render())


def trial(model, offset, target):
    try:
        ok, rise, _ = execute(model, reset(model, offset), target)
    except RuntimeError as exc:
        if str(exc) != "Unreachable":
            raise
        return False, 0.0
    return ok, round(1000 * rise, 3)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--model", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument(
        "--policy", type=Path, help="Skip training and evaluate saved table"
    )
    args = parser.parse_args()
    root = next(
        p for p in Path(__file__).resolve().parents if (p / "sim_mujoco").is_dir()
    )
    model = build_model(
        root / "sim_mujoco/configuration/robot/x2_urdf_v1.4/scene_test1.xml"
    )
    net = cv2.dnn.readNetFromONNX(str(args.model))
    args.out.mkdir(parents=True, exist_ok=True)
    cv2.setNumThreads(1)
    values = np.zeros((3, len(GAINS)))
    counts = np.zeros_like(values)
    if args.policy:
        saved = json.loads(args.policy.read_text())
        if saved["gains"] != list(GAINS):
            raise ValueError("Incompatible policy")
        values[:] = saved["q"]
        counts[:] = saved["counts"]
    with mj.Renderer(model, height=480, width=640) as renderer:
        renderer.enable_depth_rendering()
        for split, cases in [("train", TRAIN), ("test", TEST)]:
            if split == "train" and args.policy:
                continue
            totals = {}
            with (args.out / (split + ".jsonl")).open("w") as log:
                for i, (offset, drift) in enumerate(cases):
                    path = args.out / f"{split}_{i}.npz"
                    point, red = observe(model, renderer, net, offset, path)
                    center = observe(
                        model,
                        renderer,
                        None,
                        offset + drift,
                        args.out / f"{split}_{i}_updated.npz",
                    )
                    delta = center - point
                    state = int(np.digitize(np.linalg.norm(delta[:2]), [0.012, 0.030]))
                    actions = [point + np.clip(g * delta, -0.05, 0.05) for g in GAINS]
                    if split == "train":
                        choices = dict(enumerate(actions))
                    else:
                        best = (
                            int(np.argmax(values[state])) if counts[state].all() else 2
                        )
                        choices = {
                            "red_static": red,
                            "gg_static": point,
                            "depth_refresh": center,
                            "policy": actions[best],
                        }
                    cache = {}
                    for key, target in choices.items():
                        token = tuple(target)
                        if token not in cache:
                            cache[token] = trial(model, offset + drift, target)
                        ok, rise = cache[token]
                        reward = float(ok) + 0.1 * np.clip(rise / 75, 0, 1)
                        if split == "train":
                            counts[state, key] += 1
                            values[state, key] += (
                                reward - values[state, key]
                            ) / counts[state, key]
                        totals[key] = totals.get(key, 0) + int(ok)
                        row = {
                            "case": i,
                            "offset_mm": offset,
                            "drift_mm": drift,
                            "state": state,
                            "gg": point.tolist(),
                            "center": center.tolist(),
                            "method": key,
                            "target": target.tolist(),
                            "success": ok,
                            "rise_mm": rise,
                            "reward": reward,
                        }
                        print(json.dumps(row), file=log, flush=True)
                    print(
                        split,
                        i + 1,
                        state,
                        point.round(4),
                        center.round(4),
                        totals,
                        flush=True,
                    )
            if split == "train":
                (args.out / "policy.json").write_text(
                    json.dumps(
                        {
                            "gains": GAINS,
                            "q": values.tolist(),
                            "counts": counts.tolist(),
                        },
                        indent=2,
                    )
                )


if __name__ == "__main__":
    main()
