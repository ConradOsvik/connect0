import { Engine } from "./engine.ts";
import type { Analysis, Outcome } from "./engine.ts";
import wasmUrl from "./engine.wasm?url";

/** What decides on a move, and for how many simulations. */
export interface Thinker {
  simulations: number;
  /** Rounds of training of the network to use, or none for the plain search. */
  round?: number;
}

export interface Request {
  id: number;
  moves: Array<number>;
  thinker: Thinker;
}

export type Reply =
  | { type: "outcome"; id: number; outcome: Outcome }
  | { type: "analysis"; id: number; analysis: Analysis; done: boolean }
  | { type: "error"; message: string };

/** How long to search before reporting progress and checking for a new request. */
const REPORT_EVERY_MS = 80;
/** Simulations between looks at the clock. The network is slower per simulation. */
const BATCH = 500;
const NETWORK_BATCH = 4;
/** Slow phones move after this long, even if they have looked at fewer positions. */
const NETWORK_LIMIT_MS = 2000;

const networkUrls = import.meta.glob<string>("./networks/*.bin", {
  eager: true,
  import: "default",
  query: "?url",
});

const reply = (message: Reply) => self.postMessage(message);

const engine = WebAssembly.instantiateStreaming(fetch(wasmUrl)).then(
  ({ instance }) => new Engine(instance),
);

const networks = new Map<number, Promise<ArrayBuffer>>();
let loadedRound: number | undefined;

async function download(round: number): Promise<ArrayBuffer> {
  const name = String(round).padStart(3, "0");
  const response = await fetch(networkUrls[`./networks/${name}.bin`]);
  if (!response.ok) {
    throw new Error(`Could not load network ${name}: ${response.status}`);
  }
  return response.arrayBuffer();
}

/** Downloads each network once, the first time it is needed. */
function network(round: number): Promise<ArrayBuffer> {
  let file = networks.get(round);
  if (!file) {
    file = download(round);
    networks.set(round, file);
  }
  return file;
}

let latest = 0;

async function handle({ id, moves, thinker }: Request) {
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

  const { round, simulations } = thinker;
  if (round === undefined) {
    ready.startSearch(Math.floor(Math.random() * 2 ** 32));
  } else {
    const file = await network(round);
    if (id !== latest) {
      return;
    }
    if (loadedRound !== round) {
      ready.loadNetwork(file);
      loadedRound = round;
    }
    // Another request may have moved the board during the download.
    ready.setPosition(moves);
    ready.startNetworkSearch();
  }

  const batch = round === undefined ? BATCH : NETWORK_BATCH;
  const deadline = round === undefined ? Infinity : performance.now() + NETWORK_LIMIT_MS;
  let remaining = simulations;
  while (remaining > 0 && id === latest) {
    const reportAt = performance.now() + REPORT_EVERY_MS;
    while (remaining > 0 && performance.now() < reportAt) {
      const count = Math.min(batch, remaining);
      ready.search(count);
      remaining -= count;
    }
    if (performance.now() >= deadline) {
      remaining = 0;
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
