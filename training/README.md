# Training

This is where the neural network is trained. It starts with just the rules of Connect 4 and gets better by playing against itself, like AlphaZero.

1. **Play:** the network plays 1,024 games against itself at once. For each move, a tree search looks ahead to find something better than the network's first guess.
2. **Learn:** the network practices predicting which moves the search picked and who won.
3. **Repeat:** a better network makes the search better, so the next games are better to learn from.

## Start

You need [uv](https://docs.astral.sh/uv/) and Rust. The engine is compiled automatically, including when you change the Rust code.

```sh
uv sync
uv run pytest
```

## Train

```sh
uv run python -m connect0.train
```

After each iteration, the network plays 100 games against the plain search from the website. A score of 50% means they are equally good. The network gets 100 simulations per move and the plain search gets 10,000.

Every iteration is saved to `out/` as an ONNX file. Run with `--help` to see the settings.

## Put it on the website

```sh
uv run python -m connect0.publish 0 5 10 20 40
```

This converts the chosen iterations to small files for the website and copies them to `apps/web`. The slider's steps are listed in `LEVELS` in `apps/web/src/lib/game.svelte.ts`.

## Files

- `network.py`: the network and how it learns
- `play.py`: connects the network to the games in the Rust engine
- `replay.py`: stores recent positions to train on
- `train.py`: the training loop
- `export.py`: saves the network as ONNX
- `publish.py`: converts ONNX files for the website
