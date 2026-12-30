"""Converts exported networks to the engine's format and copies them to the website.

    uv run python -m connect0.publish 0 5 10 20 40

The format is described in `crates/engine/src/network.rs`.
"""

import argparse
import struct
from pathlib import Path

import numpy as np
import onnx
from connect0_engine import COLS, ROWS

WEBSITE = Path(__file__).parents[3] / "apps/web/src/lib/engine/networks"


def convert(path: Path) -> bytes:
    tensors = {
        tensor.name: onnx.numpy_helper.to_array(tensor)
        for tensor in onnx.load(path).graph.initializer
    }
    # Named after their place in the trunk: trunk.0, trunk.3, and so on.
    trunk = sorted(
        {name.rpartition(".")[0] for name in tensors if name.startswith("trunk.")},
        key=lambda name: int(name.split(".")[1]),
    )
    channels = len(tensors[f"{trunk[0]}.bias"])

    parts = []
    for name in trunk:
        # (out, in, row, col) to (row, col, in, out)
        parts += [tensors[f"{name}.weight"].transpose(2, 3, 1, 0), tensors[f"{name}.bias"]]
    for name in ("policy", "value"):
        # (out, channel x cell) to (cell, channel, out)
        weight = tensors[f"{name}.weight"].reshape(-1, channels, ROWS * COLS)
        parts += [weight.transpose(2, 1, 0), tensors[f"{name}.bias"]]
    values = np.concatenate([part.ravel() for part in parts]).astype("<f2")
    return struct.pack("<II", channels, len(trunk)) + values.tobytes()


def main() -> None:
    parser = argparse.ArgumentParser(description="Copy trained networks to the website.")
    parser.add_argument("rounds", type=int, nargs="+")
    parser.add_argument("--from", dest="source", type=Path, default=Path("out"))
    args = parser.parse_args()

    WEBSITE.mkdir(parents=True, exist_ok=True)
    for number in args.rounds:
        target = WEBSITE / f"{number:03}.bin"
        target.write_bytes(convert(args.source / f"{number:03}.onnx"))
        print(f"{target.name}  {target.stat().st_size / 1000:.0f} KB")


if __name__ == "__main__":
    main()
