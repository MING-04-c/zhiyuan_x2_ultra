"""Offline X2 community ONNX segmentation, optional aligned depth in metres."""

import argparse
import ast
import json
from pathlib import Path

import cv2
import numpy as np
import onnxruntime as ort


def detect(session, image, threshold, prompts=None, names=None):
    h, w = image.shape[:2]
    scale = 640 / max(h, w)
    nw, nh = round(w * scale), round(h * scale)
    x, y = (640 - nw) // 2, (640 - nh) // 2
    canvas = np.full((640, 640, 3), 114, np.uint8)
    canvas[y : y + nh, x : x + nw] = cv2.resize(image, (nw, nh))
    blob = cv2.dnn.blobFromImage(canvas, 1 / 255, swapRB=True)
    inputs = {"images": blob}
    if prompts is not None:
        inputs["prompts"] = prompts
    else:
        names = ast.literal_eval(session.get_modelmeta().custom_metadata_map["names"])
    pred, proto = session.run(None, inputs)
    if pred.shape == (1, 39, 8400) or prompts is not None:
        rows = pred[0].T
        classes = rows[:, 4 : 4 + len(names)]
        scores = classes.max(1)
        boxes = rows[:, :4].copy()
        boxes[:, :2] -= boxes[:, 2:] / 2
        keep = np.asarray(
            cv2.dnn.NMSBoxes(boxes.tolist(), scores.tolist(), threshold, 0.45), int
        ).ravel()
        boxes[:, 2:] += boxes[:, :2]
        rows = np.column_stack((boxes, scores, classes.argmax(1), rows[:, -32:]))[keep]
    elif pred.shape == (1, 300, 38):
        rows = pred[0]
    else:
        raise ValueError(f"Unexpected detector shape {pred.shape}")
    accepted = []
    for row in sorted(rows, key=lambda r: -r[4]):
        if row[4] < threshold:
            continue
        a, b, c, d = np.clip(np.rint(row[:4]), 0, 640).astype(int)
        mask = cv2.resize(
            (row[6:] @ proto[0].reshape(32, -1)).reshape(160, 160), (640, 640)
        )
        roi = np.zeros((640, 640), np.uint8)
        roi[b:d, a:c] = mask[b:d, a:c] > 0
        region = cv2.resize(
            roi[y : y + nh, x : x + nw], (w, h), interpolation=cv2.INTER_NEAREST
        )
        if region.any():
            # Several prompts describe the same object. Retain its highest score.
            small = roi[::4, ::4]
            if any(
                (small & prev).sum() > 0.65 * (small | prev).sum() for prev in accepted
            ):
                continue
            accepted.append(small)
            yield names[int(row[5])], float(row[4]), region


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("image", type=Path)
    p.add_argument(
        "--model", type=Path, default=Path.home() / ".cache/x2_grasp/yoloe_task4.onnx"
    )
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--threshold", type=float, default=0.25)
    p.add_argument("--depth", type=Path, help="Registered float depth .npy in metres")
    p.add_argument(
        "--intrinsics", type=float, nargs=4, metavar=("FX", "FY", "CX", "CY")
    )
    args = p.parse_args()
    image = cv2.imread(str(args.image))
    if image is None or not 0 < args.threshold < 1:
        p.error("Check input image and threshold")
    depth = None
    if args.depth:
        depth = np.load(args.depth, allow_pickle=False)
        if (
            depth.shape != image.shape[:2]
            or depth.dtype.kind != "f"
            or not args.intrinsics
            or min(args.intrinsics[:2]) <= 0
            or not np.isfinite(args.intrinsics).all()
        ):
            p.error("Need aligned float depth and valid intrinsics")
        fx, fy, cx, cy = args.intrinsics
    session = ort.InferenceSession(str(args.model), providers=["CPUExecutionProvider"])
    results = []
    args.out.mkdir(parents=True, exist_ok=True)
    for i, (label, score, mask) in enumerate(detect(session, image, args.threshold)):
        dist = cv2.distanceTransform(mask, cv2.DIST_L2, 5)
        v, u = map(int, np.unravel_index(dist.argmax(), mask.shape))
        item = {
            "label": label,
            "score": round(score, 4),
            "pixel": [u, v],
            "surface_camera_m": None,
        }
        if depth is not None:
            patch = np.s_[max(0, v - 3) : v + 4, max(0, u - 3) : u + 4]
            z = depth[patch]
            valid = z[(mask[patch] > 0) & np.isfinite(z) & (z > 0)]
            if valid.size >= 9:
                z = float(np.median(valid))
                item["surface_camera_m"] = [(u - cx) * z / fx, (v - cy) * z / fy, z]
        item["mask"] = f"mask_{i}.png"
        if not cv2.imwrite(str(args.out / item["mask"]), 255 * mask):
            raise OSError("Cannot save mask")
        results.append(item)
        cv2.drawContours(
            image,
            cv2.findContours(mask, cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_SIMPLE)[0],
            -1,
            (0, 220, 80),
            2,
        )
        cv2.drawMarker(image, (u, v), (0, 180, 255))
        cv2.putText(
            image,
            f"{i} {score:.2f}",
            (u, max(16, v - 12)),
            cv2.FONT_HERSHEY_SIMPLEX,
            0.5,
            (0, 220, 80),
            2,
        )
    if not cv2.imwrite(str(args.out / "preview.png"), image):
        raise OSError("Cannot save preview")
    report = json.dumps(results, indent=2)
    (args.out / "detections.json").write_text(report)
    print(report)


if __name__ == "__main__":
    main()
