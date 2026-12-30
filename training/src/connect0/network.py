"""The policy and value network.

Shapes, where N is the batch size:

    positions  (N, 2, 6, 7)  1 where there is a disc: the mover's, then the opponent's
    policy     (N, 7)        one number per column
    win_rate   (N,)          1 is a win, 0.5 a draw, 0 a loss, for the player to move
"""

import torch
from torch import Tensor, nn
from torch.nn import functional as F

CONVOLUTIONS = 4
CELLS = 6 * 7


class Network(nn.Module):
    def __init__(self, channels: int = 64) -> None:
        super().__init__()
        layers: list[nn.Module] = []
        for index in range(CONVOLUTIONS):
            layers += [
                nn.Conv2d(2 if index == 0 else channels, channels, kernel_size=3, padding=1),
                nn.BatchNorm2d(channels),
                nn.ReLU(),
            ]
        self.trunk = nn.Sequential(*layers, nn.Flatten())
        self.policy = nn.Linear(channels * CELLS, 7)
        self.value = nn.Linear(channels * CELLS, 1)

    def forward(self, positions: Tensor) -> tuple[Tensor, Tensor]:
        """Returns logits of shape (N, 7) and (N,)."""
        features = self.trunk(positions)
        return self.policy(features), self.value(features).squeeze(1)


def predict(network: nn.Module, positions: Tensor) -> tuple[Tensor, Tensor]:
    """Returns (policy, win_rate) as probabilities. Full columns are not masked."""
    network.eval()
    with torch.inference_mode():
        policy, value = network(positions)
        return policy.softmax(dim=1), value.sigmoid()


def compute_loss(
    network: nn.Module, positions: Tensor, policies: Tensor, results: Tensor
) -> tuple[Tensor, Tensor]:
    """Returns (policy_loss, value_loss).

    `policies` holds the search's visit shares per column, and `results` the
    outcome for the player to move.
    """
    policy, value = network(positions)
    return (
        F.cross_entropy(policy, policies),
        F.binary_cross_entropy_with_logits(value, results),
    )


def train_step(
    network: nn.Module,
    optimizer: torch.optim.Optimizer,
    positions: Tensor,
    policies: Tensor,
    results: Tensor,
) -> tuple[float, float]:
    """Runs one optimizer step and returns (policy_loss, value_loss)."""
    network.train()
    policy_loss, value_loss = compute_loss(network, positions, policies, results)
    optimizer.zero_grad()
    (policy_loss + value_loss).backward()
    optimizer.step()
    return policy_loss.item(), value_loss.item()
