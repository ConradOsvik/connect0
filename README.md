# ConnectZero

**[Play it at connect0.osvik.dev](https://connect0.osvik.dev)**

[![A finished game of four in a row, won by connect0](apps/web/static/share.png)](https://connect0.osvik.dev)

Four in a row against an AI that taught itself the game, running entirely in your browser. You can watch it weigh every move as it thinks.

There are two opponents, and neither has an opening book or hand-written strategy:

- **Neural network:** learned by playing itself, starting from only the rules. A slider picks how much training it has had.
- **Plain search:** never learns, and judges moves by finishing thousands of games at random.

## Development

You need Node 22.18 or newer, pnpm, and Rust from [rustup](https://rustup.rs), which installs the WebAssembly target on the first build.

```bash
pnpm install
pnpm dev      # compile the engine and start the dev server
pnpm test     # engine tests, then web tests
pnpm check    # format, lint and type-check
pnpm build    # static production build
```

The engine is compiled when `dev` starts. After changing Rust code, run `pnpm --filter web wasm` and reload.

## How it fits together

- `crates/engine`: the rules on bitboards, a plain search, and an AlphaZero search guided by a neural network. Plain Rust with no dependencies.
- `crates/engine-wasm`: the functions the browser can call.
- `crates/engine-py`: Python bindings that play many games at once, for training.
- `training`: teaches the network through self-play. See its [README](training/README.md).
- `apps/web`: a prerendered SvelteKit app. The engine runs in a Web Worker, so the page stays responsive while it thinks.

## Deployment

The site is static files on Cloudflare, configured in `apps/web/cloudflare.config.ts`. Every push to `main` is tested, built and deployed with `scripts/cloudflare-build.sh`, and pull requests get a preview link. To deploy by hand:

```bash
pnpm --filter web run deploy
```
