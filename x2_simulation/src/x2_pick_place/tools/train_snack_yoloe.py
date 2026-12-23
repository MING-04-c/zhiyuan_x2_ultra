"""Fine-tune YOLOE-11 instance segmentation on reviewed snack polygons."""

import argparse
import math
import os
from pathlib import Path

import yaml


def check_dataset(config_path):
    data = yaml.safe_load(config_path.read_text(encoding="utf-8"))
    if not isinstance(data, dict):
        raise ValueError("data.yaml 必须包含 train、val 和 names")
    names = data["names"]
    if isinstance(names, dict):
        names = [names[index] for index in range(len(names))]
    if not names or any(not isinstance(name, str) or not name.strip() for name in names):
        raise ValueError("data.yaml 的 names 必须列出商品类别")
    root = config_path.parent / data.get("path", "")
    image_paths = {}
    for split in ("train", "val"):
        images = (root / data[split]).resolve()
        if images.parent.name != "images":
            raise ValueError(f"{split} 应指向 images 下的图片目录")
        labels = images.parent.with_name("labels") / images.name
        image_paths[split] = sorted(
            path for path in images.iterdir()
            if path.is_file() and path.suffix.lower() in {".png", ".jpg", ".jpeg"}
        )
        if not image_paths[split]:
            raise ValueError(f"{split} 没有图片：{images}")
        counts = [0] * len(names)
        for image in image_paths[split]:
            label = labels / f"{image.stem}.txt"
            for number, line in enumerate(label.read_text().splitlines(), start=1):
                fields = line.split()
                if not fields:
                    continue
                index = int(fields[0])
                coordinates = [float(value) for value in fields[1:]]
                if (
                    not 0 <= index < len(names)
                    or len(coordinates) < 6
                    or len(coordinates) % 2
                    or not all(math.isfinite(value) and 0 <= value <= 1 for value in coordinates)
                ):
                    raise ValueError(f"{label}:{number} 无效的 YOLO 实例轮廓")
                counts[index] += 1
        print(f"{split}: {len(image_paths[split])} 张图，实例数量 {dict(zip(names, counts))}")
        if not all(counts):
            missing = "、".join(name for name, count in zip(names, counts) if not count)
            raise ValueError(f"{split} 缺少标注类别：{missing}")
    if set(image_paths["train"]) & set(image_paths["val"]):
        raise ValueError("train 和 val 指向了同一批文件")
    return names, image_paths["val"][0]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("data", type=Path, help="预览标注工具生成的 data.yaml")
    parser.add_argument("--check", action="store_true", help="仅检查数据集，不启动训练")
    parser.add_argument("--weights", type=Path, help="本地 YOLOE-11s-seg 预训练 .pt")
    parser.add_argument("--epochs", type=int, default=60)
    parser.add_argument("--batch", type=int, default=1)
    parser.add_argument("--device", default="0")
    args = parser.parse_args()
    config = args.data.expanduser().resolve()
    try:
        names, validation_image = check_dataset(config)
    except (OSError, ValueError, KeyError, TypeError, yaml.YAMLError) as exc:
        parser.error(str(exc))
    if args.check:
        return

    import ast

    import cv2
    import onnxruntime as ort
    from ultralytics import YOLOE
    from ultralytics.models.yolo.yoloe import YOLOEPESegTrainer

    from snack_vision import detect

    workspace = Path(__file__).resolve().parents[3]
    data_dir = Path(os.environ.get("X2_DATA_DIR", workspace.parent.parent / "x2_data"))
    weights = args.weights or data_dir / "weights/yoloe-11s-seg.pt"
    weights = weights.expanduser().resolve()
    weights.parent.mkdir(parents=True, exist_ok=True)
    model = YOLOE(str(weights))
    model.train(
        trainer=YOLOEPESegTrainer,
        data=str(config),
        imgsz=640,
        epochs=args.epochs,
        batch=args.batch,
        device=args.device,
        workers=2,
        patience=15,
        project=str(data_dir.expanduser().resolve() / "runs"),
        name="snack_yoloe",
    )
    checkpoint = YOLOE(str(model.trainer.best))
    exported = checkpoint.export(
        format="onnx", imgsz=640, batch=1, dynamic=False, nms=True,
        max_det=300, conf=0.05, opset=17, simplify=False, device="cpu",
    )
    session = ort.InferenceSession(str(exported), providers=["CPUExecutionProvider"])
    exported_names = ast.literal_eval(session.get_modelmeta().custom_metadata_map["names"])
    if [exported_names[index] for index in range(len(exported_names))] != names:
        raise RuntimeError("ONNX 中的类别顺序与 data.yaml 不一致")
    image = cv2.imread(str(validation_image))
    if image is None:
        raise RuntimeError(f"无法读取验证原图：{validation_image}")
    list(detect(session, image, 0.25))
    print(f"预览模型：{exported}")


if __name__ == "__main__":
    main()
