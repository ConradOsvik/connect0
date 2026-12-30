import { Engine } from "./engine.ts";
import type { Analysis, Outcome } from "./engine.ts";
import wasmUrl from "./engine.wasm?url";

export interface Request {
  id: number;
  moves: Array<number>;
  /** Simulated games to play. */
  simulations: number;
}

export type Reply =
  | { type: "outcome"; id: number; outcome: Outcome }
  | { type: "analysis"; id: number; analysis: Analysis; done: boolean }
  | { type: "error"; message: string };

/** How long to search before reporting progress and checking for a new request. */
const REPORT_EVERY_MS = 80;
const BATCH = 500;

const reply = (message: Reply) => self.postMessage(message);

const engine = WebAssembly.instantiateStreaming(fetch(wasmUrl)).then(
  ({ instance }) => new Engine(instance),
);

let latest = 0;

async function handle({ id, moves, simulations }: Request) {
  latest = id;
  const ready = await engine;
  if (id !== latest) {
    return;
  }

  const outcome = ready.setPosition(moves);
  reply({ type: "outcome", id, outcome });
  if (outcome.status !== "ongoing") {
    return;
  }

  ready.startSearch(Math.floor(Math.random() * 2 ** 32));
  let remaining = simulations;
  while (remaining > 0 && id === latest) {
    const reportAt = performance.now() + REPORT_EVERY_MS;
    while (remaining > 0 && performance.now() < reportAt) {
      const count = Math.min(BATCH, remaining);
      ready.search(count);
      remaining -= count;
    }
    reply({ type: "analysis", id, analysis: ready.analysis(), done: remaining === 0 });
    // Lets a newer request in, which then ends this loop.
    await new Promise((resolve) => {
      setTimeout(resolve);
    });
  }
}

self.addEventListener("message", (event: MessageEvent<Request>) => {
  handle(event.data).catch((error: unknown) => {
    reply({ type: "error", message: String(error) });
  });
});
