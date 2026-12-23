"""Export the Cornell GG-CNN quality head for OpenCV DNN (CPU)."""

import hashlib
import io
import sys
import zipfile
from pathlib import Path

import torch
from torch import nn

archive = Path(sys.argv[1]).read_bytes()
if (
    hashlib.sha256(archive).hexdigest()
    != "465ef506f1fad68cf1ce461fbda3bbe0686ab9ed221e25db8e87b803c9527514"
):
    raise ValueError("Expected upstream ggcnn_weights_cornell.zip v0.1")
with zipfile.ZipFile(io.BytesIO(archive)) as z:
    weights = torch.load(
        io.BytesIO(z.read("ggcnn_weights_cornell/ggcnn_epoch_23_cornell_statedict.pt")),
        map_location="cpu",
        weights_only=True,
    )

layers = []
for name, stride, padding in [
    ("conv1", 3, 3),
    ("conv2", 2, 2),
    ("conv3", 2, 1),
    ("convt1", 2, 1),
    ("convt2", 2, 2),
    ("convt3", 3, 3),
    ("pos_output", 1, 0),
]:
    w = weights[name + ".weight"]
    a, b, k, _ = w.shape
    if name.startswith("convt"):
        layer = nn.ConvTranspose2d(a, b, k, stride, padding, output_padding=1)
    else:
        layer = nn.Conv2d(b, a, k, stride, padding)
    layer.load_state_dict({"weight": w, "bias": weights[name + ".bias"]})
    layers.extend([layer, nn.ReLU()])
net = nn.Sequential(*layers[:-1]).eval()
torch.onnx.export(net, torch.zeros(1, 1, 300, 300), sys.argv[2], opset_version=12)
