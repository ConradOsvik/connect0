import numpy as np
from numpy.typing import NDArray

ROWS: int
COLS: int

Floats = NDArray[np.float32]

def evaluate(network: bytes, positions: Floats) -> tuple[Floats, Floats]:
    """Runs a published network the way the website does. Returns (policy, win_rate)."""

class SelfPlay:
    """Many games at once, where the network plays both sides. Never runs out."""

    def __init__(
        self, games: int, simulations: int, random_openings: float, seed: int
    ) -> None:
        """`random_openings` is the share of games that skip the usual start, 0 to 1."""

    def positions(self) -> Floats:
        """Positions waiting for the network, shape (games, 2, ROWS, COLS)."""

    def step(self, policy: Floats, win_rate: Floats) -> None:
        """Answers `positions()`: policy is (games, COLS), win_rate is (games,)."""

    def take_samples(self) -> tuple[Floats, Floats, Floats]:
        """Positions, search policies and results from games finished since last time.

        Results are for the player to move: 1 for a win, 0.5 a draw, 0 a loss.
        """

class Match:
    """The network against the plain search, half the games starting each way."""

    def __init__(
        self, games: int, simulations: int, opponent_simulations: int, seed: int
    ) -> None: ...
    def positions(self) -> Floats:
        """Like `SelfPlay.positions`, but shrinks as games finish. Empty at the end."""

    def step(self, policy: Floats, win_rate: Floats) -> None: ...
    def score(self) -> tuple[float, float]:
        """The network's share of the points when going first, and going second."""
