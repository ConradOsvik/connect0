import numpy as np
import torch
from connect0_engine import COLS, ROWS
from torch import Tensor


class Replay:
    """Ring buffer of the newest self-play positions."""

    def __init__(self, capacity: int, seed: int) -> None:
        self.positions = np.zeros((capacity, 2, ROWS, COLS), np.float32)
        self.policies = np.zeros((capacity, COLS), np.float32)
        self.results = np.zeros(capacity, np.float32)
        self.capacity = capacity
        self.added = 0
        self.rng = np.random.default_rng(seed)

    def __len__(self) -> int:
        return min(self.added, self.capacity)

    def add(self, positions: np.ndarray, policies: np.ndarray, results: np.ndarray) -> None:
        slots = np.arange(self.added, self.added + len(results)) % self.capacity
        self.positions[slots] = positions
        self.policies[slots] = policies
        self.results[slots] = results
        self.added += len(results)

    def sample(self, size: int, device: torch.device) -> tuple[Tensor, Tensor, Tensor]:
        """Returns a random batch with about half the positions mirrored left to right."""
        picks = self.rng.integers(len(self), size=size)
        positions, policies = self.positions[picks], self.policies[picks]
        mirrored = self.rng.random(size) < 0.5
        positions[mirrored] = positions[mirrored, :, :, ::-1]
        policies[mirrored] = policies[mirrored, ::-1]
        batch = (positions, policies, self.results[picks])
        positions, policies, results = (torch.from_numpy(part).to(device) for part in batch)
        return positions, policies, results
