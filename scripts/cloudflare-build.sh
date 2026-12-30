#!/usr/bin/env bash
# The build command on Cloudflare, whose build machines come without Rust.
set -euo pipefail

curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none
source "$HOME/.cargo/env"
rustup toolchain install

# A failing test stops the deploy.
pnpm run test

# Without the cache, tasks can see `CLOUDFLARE_PREVIEW_BUILD`, which is set for previews.
pnpm exec vp run --no-cache web#build
