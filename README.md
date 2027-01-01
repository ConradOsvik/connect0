# ConnectZero

**[Play it at connect0.osvik.dev](https://connect0.osvik.dev)**

[![A finished game of Connect 4, won by the AI](apps/web/static/share.png)](https://connect0.osvik.dev)

Play Connect 4 against an AI in your browser. I trained it by having it play thousands of games against itself, using the same approach as DeepMind's AlphaZero.

You can choose how much training the AI has had, or play against a simpler one with no training at all.

## How the AI works

Both opponents use Monte Carlo tree search (MCTS): they try out moves, see how things might go, and spend more time on the moves that look good. The difference is how they judge a position.

- **Neural network:** the network looks at the board, suggests good moves and estimates who is winning. The search uses this to decide what to look at next.
- **Plain search:** plays random moves until the game ends, over and over, and counts who wins.

## Development

You need Node 22.18 or newer, pnpm, and Rust from [rustup](https://rustup.rs), which installs the WebAssembly target on the first build.

```bash
pnpm install
pnpm dev      # compile the engine and start the dev server
pnpm test     # engine tests, then web tests
pnpm check    # format, lint and type-check
pnpm build    # static production build
```

`pnpm dev` compiles the engine when it starts. If you change the Rust code, run `pnpm --filter web wasm` and reload.

## Project structure

- `crates/engine`: the game rules, both searches and the code that runs the network. Written in Rust with no dependencies.
- `crates/engine-wasm`: makes the engine available in the browser.
- `crates/engine-py`: makes the engine available in Python, and plays many games at once for training.
- `training`: trains the network. See the [training README](training/README.md).
- `apps/web`: the website, built with SvelteKit. The engine runs in a Web Worker, so the page doesn't freeze while the AI is thinking.

## Deployment

The site is static files on Cloudflare, configured in `apps/web/cloudflare.config.ts`. Every push to `main` is tested, built and deployed with `scripts/cloudflare-build.sh`, and pull requests get a preview link. To deploy by hand:

```bash
pnpm --filter web run deploy
```
