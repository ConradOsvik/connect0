import torch
from connect0_engine import Match, SelfPlay
from torch import nn

from connect0.network import predict


def answer(games: SelfPlay | Match, network: nn.Module, device: torch.device) -> None:
    """Evaluates every waiting position in one batch and hands back the answers."""
    positions = torch.from_numpy(games.positions()).to(device)
    policy, win_rate = predict(network, positions)
    games.step(policy.cpu().numpy(), win_rate.cpu().numpy())


def play_match(
    network: nn.Module,
    device: torch.device,
    *,
    games: int,
    simulations: int,
    opponent_simulations: int,
    seed: int = 0,
) -> tuple[float, float]:
    """Plays the plain search from the website.

    Returns the network's score when going first and when going second, 0 to 1.
    A win counts as 1 and a draw as 0.5.
    """
    match = Match(games, simulations, opponent_simulations, seed)
    while len(match.positions()) > 0:
        answer(match, network, device)
    return match.score()
