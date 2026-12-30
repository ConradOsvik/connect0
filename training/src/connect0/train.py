"""Trains the network through self-play: `uv run python -m connect0.train`."""

import argparse
import time
from pathlib import Path

import torch
from connect0_engine import SelfPlay

from connect0.export import export
from connect0.network import Network, train_step
from connect0.play import answer, play_match
from connect0.replay import Replay


def pick_device() -> torch.device:
    if torch.cuda.is_available():
        return torch.device("cuda")
    if torch.backends.mps.is_available():
        return torch.device("mps")
    return torch.device("cpu")


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(formatter_class=argparse.ArgumentDefaultsHelpFormatter)
    add = parser.add_argument
    add("--iterations", type=int, default=40)
    add("--games", type=int, default=1024, help="games played side by side")
    add("--positions", type=int, default=20_000, help="new positions per iteration")
    add("--simulations", type=int, default=100, help="simulations per self-play move")
    add("--random-openings", type=float, default=0.5, help="share of games with one")
    add("--batch-size", type=int, default=512)
    add("--reuse", type=float, default=4, help="times each position is trained on")
    add("--memory", type=int, default=200_000, help="positions to remember")
    add("--learning-rate", type=float, default=1e-3)
    add("--final-learning-rate", type=float, default=1e-4)
    add("--match-games", type=int, default=100, help="games to measure progress with")
    add("--opponent", type=int, default=10_000, help="simulations for the plain search")
    add("--device", type=torch.device, default=pick_device())
    add("--seed", type=int, default=0)
    add("--out", type=Path, default=Path("out"))
    return parser.parse_args()


def main() -> None:
    args = parse_args()
    torch.manual_seed(args.seed)
    network = Network().to(args.device)
    optimizer = torch.optim.AdamW(network.parameters(), lr=args.learning_rate, weight_decay=1e-4)
    schedule = torch.optim.lr_scheduler.CosineAnnealingLR(
        optimizer, T_max=args.iterations, eta_min=args.final_learning_rate
    )
    self_play = SelfPlay(args.games, args.simulations, args.random_openings, args.seed)
    replay = Replay(args.memory, args.seed)
    export(network, args.out / "000.onnx")

    print(f"Training on {args.device}. Score is against {args.opponent:,} simulated games.")
    for iteration in range(1, args.iterations + 1):
        started = time.perf_counter()
        target = replay.added + args.positions
        before = replay.added
        while replay.added < target:
            answer(self_play, network, args.device)
            replay.add(*self_play.take_samples())

        steps = max(1, int((replay.added - before) * args.reuse / args.batch_size))
        policy_loss = value_loss = 0.0
        for _ in range(steps):
            batch = replay.sample(args.batch_size, args.device)
            losses = train_step(network, optimizer, *batch)
            policy_loss += losses[0] / steps
            value_loss += losses[1] / steps
        schedule.step()

        first, second = play_match(
            network,
            args.device,
            games=args.match_games,
            simulations=args.simulations,
            opponent_simulations=args.opponent,
            seed=args.seed + iteration,
        )
        score = (first + second) / 2
        export(network, args.out / f"{iteration:03}.onnx")
        torch.save(network.state_dict(), args.out / "latest.pt")
        print(
            f"{iteration:3}  score {score:4.0%} (first {first:4.0%}, second {second:4.0%})  policy loss {policy_loss:.3f}"
            f"  value loss {value_loss:.3f}  {time.perf_counter() - started:.0f}s",
            flush=True,
        )


if __name__ == "__main__":
    main()
