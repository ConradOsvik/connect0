import numpy as np
import pytest
import torch
from connect0_engine import Match, SelfPlay

from connect0.replay import Replay


def know_nothing(games: SelfPlay | Match) -> None:
    count = len(games.positions())
    games.step(np.full((count, 7), 1 / 7, np.float32), np.full(count, 0.5, np.float32))


def play_samples(count: int):
    games = SelfPlay(games=16, simulations=20, random_openings=0.5, seed=0)
    batches = []
    while sum(len(batch[2]) for batch in batches) < count:
        know_nothing(games)
        batches.append(games.take_samples())
    return [np.concatenate(parts) for parts in zip(*batches, strict=True)]


def test_self_play_samples():
    positions, policies, results = play_samples(500)
    assert positions.shape[1:] == (2, 6, 7)
    assert positions.sum(axis=1).max() == 1, "two discs in one cell"
    np.testing.assert_allclose(policies.sum(axis=1), 1, rtol=1e-5)
    full = positions[:, :, -1].sum(axis=1) == 1
    assert full.any() and (policies[full] == 0).all()
    assert set(results) <= {0, 0.5, 1}

    # Games are stored last position first, and its mover made the final move.
    discs = positions.sum(axis=(1, 2, 3))
    last = np.concatenate([[True], discs[1:] > discs[:-1]])
    assert (results[last] >= 0.5).all()


def test_match_finishes():
    match = Match(games=6, simulations=20, opponent_simulations=500, seed=0)
    assert len(match.positions()) == 6
    while len(match.positions()) > 0:
        know_nothing(match)
    assert all(0 <= score <= 1 for score in match.score())


def test_random_openings():
    def opening_sizes(share: float) -> set[int]:
        games = SelfPlay(games=200, simulations=2, random_openings=share, seed=0)
        return set(games.positions().sum(axis=(1, 2, 3)).astype(int).tolist())

    assert opening_sizes(0) == {0}
    assert opening_sizes(1) == set(range(1, 9))


def test_bad_answers_are_rejected():
    games = SelfPlay(games=2, simulations=20, random_openings=0, seed=0)
    with pytest.raises(ValueError, match="shapes"):
        games.step(np.zeros((3, 7), np.float32), np.zeros(3, np.float32))
    with pytest.raises(ValueError, match="probabilities"):
        games.step(np.full((2, 7), np.nan, np.float32), np.zeros(2, np.float32))


def test_replay_forgets_and_mirrors():
    replay = Replay(capacity=4, seed=0)
    for result in range(6):
        position = np.zeros((1, 2, 6, 7), np.float32)
        position[0, 0, 0, 1] = 1
        replay.add(position, np.eye(7, dtype=np.float32)[[1]], np.array([result], np.float32))
    assert len(replay) == 4

    positions, policies, results = replay.sample(100, torch.device("cpu"))
    assert set(results.tolist()) == {2, 3, 4, 5}
    assert set(policies.argmax(dim=1).tolist()) == {1, 5}
    torch.testing.assert_close(positions[:, 0, 0], policies)
