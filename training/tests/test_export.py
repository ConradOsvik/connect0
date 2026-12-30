import numpy as np
import onnxruntime
import torch

from connect0.export import export
from connect0.network import Network


def test_export_matches_pytorch(tmp_path):
    network = Network()
    path = tmp_path / "network.onnx"
    export(network, path)
    positions = torch.randint(0, 2, (3, 2, 6, 7)).float()
    session = onnxruntime.InferenceSession(path)

    for batch in (positions, positions[:1]):
        actual = session.run(["policy", "value"], {"positions": batch.numpy()})
        with torch.inference_mode():
            expected = network.eval()(batch)
        for a, b in zip(actual, expected, strict=True):
            np.testing.assert_allclose(np.asarray(a), b.numpy(), atol=1e-4)
