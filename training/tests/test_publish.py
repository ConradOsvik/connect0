import numpy as np
import pytest
import torch
from connect0_engine import evaluate

from connect0.export import export
from connect0.network import Network, predict
from connect0.publish import convert


def test_engine_matches_pytorch(tmp_path):
    torch.manual_seed(0)
    network = Network()
    owner = torch.randint(0, 3, (50, 6, 7))
    positions = torch.stack([owner == 1, owner == 2], dim=1).float()
    # Gives batch norm something to fold into the exported weights.
    network.train()(positions)

    export(network, tmp_path / "network.onnx")
    actual = evaluate(convert(tmp_path / "network.onnx"), positions.numpy())
    for a, b in zip(actual, predict(network, positions), strict=True):
        np.testing.assert_allclose(a, b.numpy(), atol=2e-3)


def test_broken_files_are_rejected():
    for data in (b"", b"\x40\0\0\0\x04\0\0\0", bytes(1000)):
        with pytest.raises(ValueError, match="not a published network"):
            evaluate(data, np.zeros((1, 2, 6, 7), np.float32))
