import pytest
import torch

from connect0.network import Network, compute_loss, predict, train_step


@pytest.fixture
def network():
    torch.manual_seed(0)
    return Network()


def random_positions(count: int) -> torch.Tensor:
    owner = torch.randint(0, 3, (count, 6, 7), generator=torch.Generator().manual_seed(1))
    return torch.stack([owner == 1, owner == 2], dim=1).float()


def test_layers(network):
    parameters = sum(p.numel() for p in network.parameters())
    assert parameters > 1_000
    assert parameters < 3_000_000


def test_forward_shapes(network):
    policy, value = network(random_positions(5))
    assert policy.shape == (5, 7)
    assert value.shape == (5,)


def test_forward_returns_logits(network):
    policy, _ = network(random_positions(64))
    assert (policy < 0).any()


def test_predict_returns_probabilities(network):
    positions = random_positions(5)
    policy, win_rate = predict(network, positions)
    assert policy.shape == (5, 7) and win_rate.shape == (5,)
    torch.testing.assert_close(policy.sum(dim=1), torch.ones(5))
    assert ((win_rate > 0) & (win_rate < 1)).all()
    assert not policy.requires_grad


def test_predict_does_not_depend_on_the_batch(network):
    positions = random_positions(5)
    together = predict(network, positions)[0]
    alone = predict(network, positions[:1])[0]
    torch.testing.assert_close(together[:1], alone)


class Uniform(torch.nn.Module):
    def forward(self, positions):
        return positions.new_zeros(len(positions), 7), positions.new_zeros(len(positions))


def test_loss_values():
    policies = torch.eye(7)[:4]
    results = torch.tensor([1.0, 0.0, 0.5, 1.0])
    policy_loss, value_loss = compute_loss(Uniform(), random_positions(4), policies, results)
    # The cross-entropy of a uniform guess is log(options).
    torch.testing.assert_close(policy_loss, torch.tensor(7.0).log())
    torch.testing.assert_close(value_loss, torch.tensor(2.0).log())


def test_learns_a_batch(network):
    positions = random_positions(32)
    generator = torch.Generator().manual_seed(2)
    policies = torch.eye(7)[torch.randint(0, 7, (32,), generator=generator)]
    results = torch.randint(0, 2, (32,), generator=generator).float()
    optimizer = torch.optim.AdamW(network.parameters(), lr=1e-3)

    first = train_step(network, optimizer, positions, policies, results)
    for _ in range(100):
        last = train_step(network, optimizer, positions, policies, results)

    assert all(isinstance(loss, float) for loss in last)
    assert last[0] < first[0] / 4, "the policy did not learn"
    assert last[1] < first[1] / 4, "the win rate did not learn"
