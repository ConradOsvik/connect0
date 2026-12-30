import logging
from pathlib import Path

import torch
from connect0_engine import COLS, ROWS
from torch import nn

# PyTorch warns on every export that torchvision, which we don't use, is missing.
logging.getLogger("torch.onnx._internal.exporter._registration").setLevel(logging.ERROR)


def export(network: nn.Module, path: Path) -> None:
    """Writes one file that maps `positions` to `policy` and `value` logits."""
    network.eval()
    device = next(network.parameters()).device
    # Any batch above 1 works as an example. The size stays flexible.
    example = torch.zeros(2, 2, ROWS, COLS, device=device)
    path.parent.mkdir(parents=True, exist_ok=True)
    torch.onnx.export(
        network,
        (example,),
        path,
        input_names=["positions"],
        output_names=["policy", "value"],
        dynamic_shapes=({0: torch.export.Dim("batch")},),
        external_data=False,
        verbose=False,
    )
