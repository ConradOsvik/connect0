export const COLS = 7;
export const ROWS = 6;

/** How many moves of the expected line are worth showing. */
const LINE_LENGTH = 4;

export type Status = "ongoing" | "won" | "draw";

export interface Outcome {
  status: Status;
  /** Cells of the winning line, numbered by `cellId`. */
  winningCells: Array<number>;
}

export interface ColumnAnalysis {
  /** Share of all simulated games that started with this column, 0 to 1. */
  share: number;
  /** Chance of winning for the player to move, 0 to 1. */
  winRate: number;
}

export interface Analysis {
  simulations: number;
  /** One entry per column, `null` when it is full or untried. */
  columns: Array<ColumnAnalysis | null>;
  bestColumn: number;
  /** The moves the engine expects next, best move first. */
  expectedLine: Array<number>;
}

/** Matches the bit layout of the Rust board. Row 0 is at the bottom. */
export function cellId(col: number, row: number): number {
  return col * (ROWS + 1) + row;
}

interface EngineExports {
  memory: WebAssembly.Memory;
  prepare_network(size: number): number;
  load_network(): number;
  reset(): void;
  play(col: number): number;
  status(): number;
  winning_cells(): bigint;
  start_search(seed: number): void;
  start_network_search(): void;
  search(simulations: number): void;
  column_visits(col: number): number;
  column_win_rate(col: number): number;
  expected_move(index: number): number;
}

const STATUSES: Array<Status> = ["ongoing", "won", "draw"];

/** Typed wrapper around the WebAssembly module built from `crates/engine-wasm`. */
export class Engine {
  #wasm: EngineExports;

  constructor(instance: WebAssembly.Instance) {
    // WebAssembly exports are untyped. The interface mirrors `crates/engine-wasm`.
    // oxlint-disable-next-line typescript/no-unsafe-type-assertion, quality/no-chained-type-assertions
    this.#wasm = instance.exports as unknown as EngineExports;
  }

  setPosition(moves: Array<number>): Outcome {
    this.#wasm.reset();
    for (const col of moves) {
      if (!this.#wasm.play(col)) {
        throw new Error(`Illegal move: column ${col} in ${moves.join(",")}`);
      }
    }
    const status = STATUSES[this.#wasm.status()];
    const mask = BigInt.asUintN(64, this.#wasm.winning_cells());
    const winningCells = Array.from({ length: COLS * (ROWS + 1) }, (_, id) => id).filter(
      (id) => (mask >> BigInt(id)) & 1n,
    );
    return { status, winningCells };
  }

  /** Loads a file from `networks/`, replacing the current network. */
  loadNetwork(file: ArrayBuffer): void {
    const address = this.#wasm.prepare_network(file.byteLength);
    new Uint8Array(this.#wasm.memory.buffer).set(new Uint8Array(file), address);
    if (!this.#wasm.load_network()) {
      throw new Error("Not a valid network file");
    }
  }

  /** Thinks with the loaded network. The game must not be over. */
  startNetworkSearch(): void {
    this.#wasm.start_network_search();
  }

  /** Thinks by finishing games with random moves. */
  startSearch(seed: number): void {
    this.#wasm.start_search(seed);
  }

  search(simulations: number): void {
    this.#wasm.search(simulations);
  }

  analysis(): Analysis {
    const visits = Array.from({ length: COLS }, (_, col) => this.#wasm.column_visits(col));
    const simulations = visits.reduce((sum, count) => sum + count, 0);
    const expectedLine: Array<number> = [];
    while (expectedLine.length < LINE_LENGTH) {
      const col = this.#wasm.expected_move(expectedLine.length);
      if (col < 0) {
        break;
      }
      expectedLine.push(col);
    }
    return {
      simulations,
      columns: visits.map((count, col) =>
        count === 0
          ? null
          : { share: count / simulations, winRate: this.#wasm.column_win_rate(col) },
      ),
      bestColumn: expectedLine[0] ?? -1,
      expectedLine,
    };
  }
}
