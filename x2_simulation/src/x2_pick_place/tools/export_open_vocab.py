"""Build independent MobileCLIP and YOLOE models for CPU ONNX Runtime."""

from pathlib import Path

import torch
from ultralytics import YOLOE

CACHE = Path(__file__).resolve().parents[3] / ".cache/yoloe"


class Segmenter(torch.nn.Module):
    def __init__(self):
        super().__init__()
        self.network = YOLOE(str(CACHE / "yoloe-11s-seg.pt")).model.float().eval()
        head = self.network.model[-1]
        head.nc = 32
        head.export = True
        head.format = "onnx"

    def forward(self, images, prompts):
        return self.network.predict(images, tpe=prompts)


if __name__ == "__main__":
    torch.set_num_threads(4)
    with torch.no_grad():
        image = torch.zeros(1, 3, 640, 640)
        features = torch.randn(1, 32, 512)
        model = Segmenter().eval()
        model(image, features)
        torch.onnx.export(
            model,
            (image, features),
            CACHE / "segment.onnx",
            input_names=["images", "prompts"],
            opset_version=17,
        )
        text = torch.jit.load(
            str(CACHE / "mobileclip_blt.ts"), map_location="cpu"
        ).eval()
        tokens = torch.zeros((1, 77), dtype=torch.long)
        tokens[0, :3] = torch.tensor([49406, 1000, 49407])
        torch.onnx.export(
            text, tokens, CACHE / "text.onnx", input_names=["tokens"], opset_version=17
        )
