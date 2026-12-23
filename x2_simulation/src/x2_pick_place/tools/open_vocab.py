"""Offline English CLIP prompts with Chinese aliases for the X2 retail demo."""

import gzip
import re
from functools import lru_cache
from itertools import pairwise
from pathlib import Path

import numpy as np
import onnxruntime as ort

CACHE = Path(__file__).resolve().parents[3] / ".cache/yoloe"
DEFAULT = "小面包，薯片，饼干，矿泉水，可乐，方便面"
ALIASES = {
    "小面包": "bread roll",
    "面包": "bread",
    "袋装面包": "bread in a plastic bag",
    "薯片": "bag of potato chips",
    "薯片袋": "bag of potato chips",
    "饼干": "packet of cookies",
    "奥利奥": "oreo cookie package",
    "矿泉水": "plastic water bottle",
    "水瓶": "water bottle",
    "饮料": "beverage bottle",
    "可乐": "coca cola bottle",
    "罐装可乐": "coca cola can",
    "牛奶": "milk carton",
    "方便面": "instant noodles package",
    "桶装方便面": "cup of instant noodles",
    "巧克力": "chocolate bar",
    "糖果": "candy",
    "纸杯": "paper cup",
    "药盒": "medicine box",
    "苹果": "apple",
    "香蕉": "banana",
    "橙子": "orange",
    "酸奶": "yogurt cup",
    "纸盒": "cardboard box",
    "火腿肠": "packaged sausage",
    "塑料袋": "plastic bag",
}


def parse_prompts(text):
    labels = {}
    for part in re.split(r"[,，、;；\n]", text):
        name = part.strip().lower()
        if not name:
            continue
        prompt = ALIASES.get(name, name)
        if not prompt.isascii() or not re.search("[a-z]", prompt):
            raise ValueError(f"请用英文描述「{name}」，例如 bag of crackers")
        labels.setdefault(prompt, name)
    if not 1 <= len(labels) <= 32:
        raise ValueError("请输入 1 至 32 个商品名，用逗号分隔")
    return tuple(labels.items())


@lru_cache(maxsize=1)
def vocabulary():
    # CLIP assigns token IDs in printable-byte order, followed by escaped bytes.
    codes = [*range(33, 127), *range(161, 173), *range(174, 256)]
    chars = list(map(chr, codes + list(range(256, 512 - len(codes)))))
    with gzip.open(CACHE / "bpe.gz", "rt", encoding="utf8") as f:
        pairs = [tuple(line.split()) for line in f.read().splitlines()[1:48895]]
    words = chars + [c + "</w>" for c in chars] + ["".join(p) for p in pairs]
    return {w: i for i, w in enumerate(words)}, {p: i for i, p in enumerate(pairs)}


def tokenize(text):
    ids, ranks = vocabulary()
    tokens = [49406]
    for word in re.findall(
        r"'s|'t|'re|'ve|'m|'ll|'d|[a-z]+|[0-9]|[^\sa-z0-9]+", text.lower()
    ):
        pieces = list(word)
        pieces[-1] += "</w>"
        while len(pieces) > 1:
            pairs = list(pairwise(pieces))
            target = min(pairs, key=lambda p: ranks.get(p, float("inf")))
            if target not in ranks:
                break
            merged = []
            i = 0
            while i < len(pieces):
                if i < len(pairs) and pairs[i] == target:
                    merged.append("".join(target))
                    i += 2
                else:
                    merged.append(pieces[i])
                    i += 1
            pieces = merged
        tokens.extend(ids[p] for p in pieces)
    tokens.append(49407)
    if len(tokens) > 77:
        raise ValueError("请缩短单个商品描述")
    return np.array([tokens + [0] * (77 - len(tokens))], dtype=np.int64)


class OpenVocabulary:
    def __init__(self, options, providers=("CPUExecutionProvider",)):
        self.segment = ort.InferenceSession(
            str(CACHE / "segment.onnx"), options, providers=list(providers)
        )
        self.encoder = ort.InferenceSession(
            str(CACHE / "text.onnx"), options, providers=["CPUExecutionProvider"]
        )

        self.embedding = lru_cache(maxsize=128)(self._embedding)

    def _embedding(self, prompt):
        return self.encoder.run(None, {"tokens": tokenize(prompt)})[0].reshape(512)

    def features(self, labels):
        features = np.zeros((1, 32, 512), np.float32)
        for i, (prompt, _) in enumerate(labels):
            features[0, i] = self.embedding(prompt)
        return features
