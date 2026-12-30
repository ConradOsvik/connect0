# Training

Teaches a neural network to play by letting it play itself, the way AlphaZero does. It starts out knowing only the rules.

1. **Play:** the network plays 1,024 games against itself at once. A tree search improves on its first instinct for every move.
2. **Learn:** the network trains to predict what the search chose, and who won.
3. **Repeat:** a better network makes for a better search, which gives better games to learn from.

## Start

You need [uv](https://docs.astral.sh/uv/) and Rust. The engine compiles by itself, also after you change its Rust code.

```sh
uv sync
uv run pytest
```

## Train

```sh
uv run python -m connect0.train
```

After each iteration, the network plays 100 games against the plain search from the website. The score is its share of the points: 50% means they are equally strong. The network gets 100 simulations per move and the plain search gets 10,000.

Every iteration is saved to `out/` as an ONNX file. Run with `--help` to see the settings.

## Put it on the website

```sh
uv run python -m connect0.publish 0 5 10 20 40
```

This converts those iterations into small files that the engine reads directly, and copies them to `apps/web`. The slider's steps are listed in `LEVELS` in `apps/web/src/lib/game.svelte.ts`.

## Files

- `network.py`: the network and how it learns
- `play.py`: connects the network to the games in the Rust engine
- `replay.py`: remembers recent positions to train on
- `train.py`: the training loop
- `export.py`: saves the network as ONNX
- `publish.py`: converts ONNX files for the website
