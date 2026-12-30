import { readFile } from "node:fs/promises";
import { beforeAll, expect, test } from "vite-plus/test";
import { cellId, Engine } from "./engine.ts";

let engine: Engine;

beforeAll(async () => {
  const bytes = await readFile(new URL("engine.wasm", import.meta.url));
  const { instance } = await WebAssembly.instantiate(bytes);
  engine = new Engine(instance);
});

test("reports the winning line", () => {
  expect(engine.setPosition([6, 0, 6, 0, 6, 0, 6])).toEqual({
    status: "won",
    winningCells: [0, 1, 2, 3].map((row) => cellId(6, row)),
  });
});

test("rejects illegal moves", () => {
  expect(() => engine.setPosition([3, 3, 3, 3, 3, 3, 3])).toThrow("Illegal move");
});

test("analyses a position", () => {
  expect(engine.setPosition([0, 6, 1, 6, 2])).toEqual({ status: "ongoing", winningCells: [] });
  engine.startSearch(1);
  engine.search(1000);
  engine.search(1000);

  const analysis = engine.analysis();
  expect(analysis.simulations).toBe(2000);
  expect(analysis.bestColumn).toBe(3);
  expect(analysis.expectedLine[0]).toBe(3);
  const shares = analysis.columns.map((column) => column?.share ?? 0);
  expect(shares.reduce((sum, share) => sum + share, 0)).toBeCloseTo(1);
});
