import { COLS, ROWS } from "./engine/engine.ts";
import type { Analysis, Outcome } from "./engine/engine.ts";
import type { Reply, Request, Thinker } from "./engine/worker.ts";
import EngineWorker from "./engine/worker.ts?worker";

export type Opponent = "network" | "search";

/** What the slider picks from: rounds of training, or simulated games per move. */
export const LEVELS: Record<Opponent, Array<number>> = {
  network: [0, 5, 10, 20, 40],
  search: [100, 1000, 10_000, 100_000, 1_000_000],
};

/** Positions the network looks at per move. With the 100 from training, it misses traps. */
const NETWORK_SIMULATIONS = 1600;

/** Simulated games used to analyse the visitor's own options. */
export const HINT_SIMULATIONS = 200_000;

/** Lets the visitor's disc land before the reply, even when the search is instant. */
const MIN_THINKING_MS = 700;

const ONGOING: Outcome = { status: "ongoing", winningCells: [] };

export interface Disc {
  /** Unique per placed disc, so a replayed move gets a fresh one. */
  id: number;
  col: number;
  row: number;
  human: boolean;
}

export class Game {
  moves = $state.raw<Array<number>>([]);
  humanStarts = $state(true);
  opponent = $state<Opponent>("network");
  /** Index into `LEVELS`. */
  level = $state(2);
  outcome = $state.raw<Outcome>(ONGOING);
  analysis = $state.raw<Analysis | null>(null);
  failed = $state(false);
  /** The visitor's estimated chance of winning, 0 to 1. */
  chance = $state(0.5);
  /** Whether the last discs to go were cleared for a new game, not undone. */
  cleared = false;

  #discIds = $state.raw<Array<number>>([]);
  #nextDiscId = 0;
  #worker: Worker | undefined;
  #requestId = 0;
  #requestedAt = 0;
  #replyTimer: ReturnType<typeof setTimeout> | undefined;

  humanToMove = $derived((this.moves.length % 2 === 0) === this.humanStarts);
  over = $derived(this.outcome.status !== "ongoing");
  humanWon = $derived(this.outcome.status === "won" && !this.humanToMove);
  canPlay = $derived(this.humanToMove && !this.over && !this.failed);
  canUndo = $derived(this.moves.length > (this.humanStarts ? 0 : 1));

  discs = $derived.by(() => {
    const heights = Array.from({ length: COLS }, () => 0);
    return this.moves.map((col, index): Disc => ({
      id: this.#discIds[index],
      col,
      row: heights[col]++,
      human: (index % 2 === 0) === this.humanStarts,
    }));
  });

  /** Connects to the engine. Browser only. Returns a cleanup function. */
  start(): () => void {
    this.#worker = new EngineWorker();
    this.#worker.addEventListener("message", (event: MessageEvent<Reply>) => {
      this.#receive(event.data);
    });
    this.#worker.addEventListener("error", () => {
      this.failed = true;
    });
    this.#consult();
    return () => {
      clearTimeout(this.#replyTimer);
      this.#worker?.terminate();
    };
  }

  height(col: number): number {
    return this.moves.filter((move) => move === col).length;
  }

  drop(col: number): void {
    if (this.canPlay && this.height(col) < ROWS) {
      this.#setMoves([...this.moves, col]);
    }
  }

  /** Takes back the visitor's last move, and the reply to it if there was one. */
  undo(): void {
    if (this.canUndo) {
      this.cleared = false;
      this.#setMoves(this.moves.slice(0, this.humanToMove ? -2 : -1));
    }
  }

  restart(humanStarts: boolean): void {
    this.humanStarts = humanStarts;
    this.chance = 0.5;
    this.cleared = true;
    this.#setMoves([]);
  }

  #setMoves(moves: Array<number>): void {
    this.#discIds = moves.map((_, index) => this.#discIds[index] ?? this.#nextDiscId++);
    this.moves = moves;
    this.outcome = ONGOING;
    this.#consult();
  }

  #opponentThinker(): Thinker {
    const level = LEVELS[this.opponent][this.level];
    return this.opponent === "network"
      ? { simulations: NETWORK_SIMULATIONS, round: level }
      : { simulations: level };
  }

  #consult(): void {
    clearTimeout(this.#replyTimer);
    this.analysis = null;
    this.#requestedAt = performance.now();
    const request: Request = {
      id: ++this.#requestId,
      moves: this.moves,
      thinker: this.humanToMove ? { simulations: HINT_SIMULATIONS } : this.#opponentThinker(),
    };
    this.#worker?.postMessage(request);
  }

  #receive(reply: Reply): void {
    if (reply.type === "error") {
      this.failed = true;
      return;
    }
    if (reply.id !== this.#requestId) {
      return;
    }
    if (reply.type === "outcome") {
      this.outcome = reply.outcome;
      if (this.over) {
        this.chance = this.outcome.status === "draw" ? 0.5 : Number(this.humanWon);
      }
      return;
    }
    this.analysis = reply.analysis;
    // An untrained network has no idea who is ahead, so only the hints count.
    if (this.humanToMove) {
      this.chance = reply.analysis.columns[reply.analysis.bestColumn]?.winRate ?? 0.5;
    }
    if (reply.done && !this.humanToMove) {
      const elapsed = performance.now() - this.#requestedAt;
      this.#replyTimer = setTimeout(
        () => this.#setMoves([...this.moves, reply.analysis.bestColumn]),
        Math.max(0, MIN_THINKING_MS - elapsed),
      );
    }
  }
}
