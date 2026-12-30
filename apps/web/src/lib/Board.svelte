<script lang="ts">
  import { cellId, COLS, ROWS } from "./engine/engine.ts";
  import type { Game } from "./game.svelte.ts";
  import { celebrate, dropIn, leave } from "./motion.ts";

  interface Props {
    game: Game;
    showChances: boolean;
    showPrediction: boolean;
  }

  let { game, showChances, showPrediction }: Props = $props();

  const columns = Array.from({ length: COLS }, (_, col) => col);

  /** The expected line as cells, numbered in the order they would be played. */
  let prediction = $derived.by(() => {
    if (!showPrediction) {
      return [];
    }
    const heights = columns.map((col) => game.height(col));
    return (game.analysis?.expectedLine ?? []).map((col, index) => ({
      col,
      row: heights[col]++,
      order: index + 1,
      human: game.humanToMove === (index % 2 === 0),
    }));
  });

  function describe(col: number): string {
    const height = game.height(col);
    const filled = height === ROWS ? "full" : `${height} of ${ROWS} filled`;
    const stats = showChances && game.analysis?.columns[col];
    const chance = stats ? `, ${Math.round(stats.winRate * 100)}% chance of winning` : "";
    return `Column ${col + 1}, ${filled}${chance}`;
  }
</script>

<div class={["board", { human: game.humanToMove, over: game.over }]}>
  {#each columns as col (col)}
    {const height = $derived(game.height(col))}
    {const stats = $derived(showChances ? game.analysis?.columns[col] : null)}
    <div class="column">
      <div
        class={["evidence", { best: col === game.analysis?.bestColumn }]}
        style:--share={stats?.share ?? 0}
        aria-hidden="true"
      >
        {#if stats}
          <span class="chance">{Math.round(stats.winRate * 100)}%</span>
          <span class="bar"></span>
        {/if}
      </div>

      <button
        class="slot"
        aria-label={describe(col)}
        aria-disabled={!game.canPlay || height === ROWS}
        onclick={() => game.drop(col)}
      >
        {#if height < ROWS}
          <span class="cell landing" style:--row={height}></span>
        {/if}
        {#each prediction.filter((move) => move.col === col) as move (move.order)}
          <span class={["cell predicted", { human: move.human }]} style:--row={move.row}>
            {move.order}
          </span>
        {/each}
        {#each game.discs.filter((disc) => disc.col === col) as disc (disc.id)}
          <!-- Keeps its value between moves, so only a new disc runs `dropIn`. -->
          {const row = $derived(disc.row)}
          {const winner = $derived(game.outcome.winningCells.indexOf(cellId(col, row)))}
          <span
            class={["cell", { loser: game.over && winner < 0 }]}
            style:--row={row}
            {@attach dropIn(row)}
            out:leave={{ row, col, cleared: () => game.cleared }}
          >
            <span
              class={["disc", { human: disc.human }]}
              {@attach winner >= 0 && celebrate(winner)}
            ></span>
          </span>
        {/each}
        <span class="face"></span>
      </button>
    </div>
  {/each}
</div>

<style>
  .board {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    --mover: var(--coral);
  }

  .board.human {
    --mover: var(--yellow);
  }

  /* The percentage rides on top of its bar. */
  .evidence {
    container-type: size;
    position: relative;
    height: clamp(5rem, 16vh, 8.5rem);
    margin-inline: 14%;
  }

  .bar {
    position: absolute;
    inset: 1.875rem 0 0.375rem;
    background: var(--mover);
    transform-origin: bottom;
    scale: 1 max(var(--share), 0.02);
    transition: scale 120ms linear;
  }

  .chance {
    position: absolute;
    inset: auto -30% 0.5rem;
    text-align: center;
    font-size: 0.9375rem;
    font-variant-numeric: tabular-nums;
    color: var(--text-soft);
    translate: 0 calc(-1 * var(--share) * (100cqh - 2.25rem));
    transition: translate 120ms linear;
  }

  .best .chance {
    font-weight: 700;
    color: var(--mover);
  }

  .slot {
    position: relative;
    display: block;
    width: 100%;
    aspect-ratio: 1 / 6;
    padding: 0;
    border: 0;
    overflow: hidden;
    background: none;
    cursor: pointer;
  }

  /* The back of the board, seen through the holes. It stops short of the edges,
     where rounding would let it show as a line between columns. */
  .slot::before {
    content: "";
    position: absolute;
    inset: 0;
    background: var(--hole);
    mask: radial-gradient(circle closest-side, #000 90%, transparent 92%) 0 0 / 100% calc(100% / 6);
    transition: background-color 120ms;
  }

  .slot[aria-disabled="true"] {
    cursor: default;
  }

  .slot:focus-visible {
    outline: none;
  }

  /* Drawn on top, because the board face would cover the button's own outline. */
  .slot:focus-visible::after {
    content: "";
    position: absolute;
    inset: 0;
    border: 3px solid var(--text);
    border-radius: 0.75rem;
  }

  /* The front of the board. It covers the discs and has holes punched in it. */
  .face {
    position: absolute;
    inset: 0;
    background: var(--board);
    mask: radial-gradient(circle closest-side, transparent 82%, #000 84%) 0 0 / 100% calc(100% / 6);
  }

  .cell {
    position: absolute;
    bottom: calc(var(--row) * 100% / 6);
    left: 0;
    display: grid;
    place-items: center;
    width: 100%;
    aspect-ratio: 1;
    transition: filter 300ms 500ms;
  }

  /* Darkened, not faded: yellow over blue would turn grey. */
  .loser {
    filter: brightness(0.5);
  }

  /* Slightly wider than the hole. The engine plays zeros, so the two sides
     differ by shape as well as colour. */
  .disc {
    width: 92%;
    height: 92%;
    border-radius: 50%;
    background: radial-gradient(circle closest-side, transparent 41%, var(--coral) 43%);
  }

  .disc.human {
    background: var(--yellow);
  }

  .predicted {
    color: var(--coral);
    font-size: clamp(0.875rem, 2.4vw, 1.25rem);
    font-weight: 600;
  }

  .predicted.human {
    color: var(--yellow);
  }

  .landing {
    clip-path: circle(46%);
    transition: background-color 120ms;
  }

  @media (hover: hover) {
    .slot[aria-disabled="false"]:hover::before {
      background: var(--hole-lit);
    }

    .slot[aria-disabled="false"]:hover .landing {
      background: var(--hole-target);
    }
  }

  .slot[aria-disabled="false"]:focus-visible .landing {
    background: var(--hole-target);
  }

  @media (prefers-reduced-motion: reduce) {
    .bar,
    .chance,
    .slot::before,
    .cell {
      transition: none;
    }
  }
</style>
