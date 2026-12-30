<script lang="ts">
  import { onMount } from "svelte";
  import Board from "#lib/Board.svelte";
  import Duel from "#lib/Duel.svelte";
  import { Game } from "#lib/game.svelte.ts";
  import Info from "#lib/Info.svelte";
  import { pushable } from "#lib/motion.ts";
  import StrengthSlider from "#lib/StrengthSlider.svelte";

  const game = new Game();
  onMount(() => game.start());

  let showChances = $state(true);
  let showPrediction = $state(false);

  let status = $derived.by(() => {
    if (game.failed) {
      return "Engine didn't load. Try reloading.";
    }
    if (game.outcome.status === "draw") {
      return "Draw";
    }
    if (game.over) {
      return game.humanWon ? "You win" : "connect0 wins";
    }
    return game.humanToMove ? "Your turn" : "Thinking";
  });

  /** Whose disc to show next to the status. */
  let yours = $derived(game.over ? game.humanWon : game.humanToMove);
  let lastReply = $derived(game.discs.findLast((disc) => !disc.human));
</script>

<svelte:head>
  <title>ConnectZero</title>
  <meta
    name="description"
    content="Four in a row against a Monte Carlo tree search, running live in your browser."
  />
</svelte:head>

<main>
  <header>
    <h1>connect0</h1>
    <Info label="How connect0 decides">
      It only knows the rules. Before each move it plays out thousands of games, focusing on the
      columns that win most. This is called Monte Carlo tree search.
    </Info>
  </header>

  <section class="play" aria-label="Board">
    <Board {game} {showChances} {showPrediction} />
  </section>

  <div class="side">
    <section class="score" aria-label="Score">
      <div class="turn">
        <p class="status" role="status">
          <span
            class={["token", { human: yours, busy: !game.humanToMove && !game.over }]}
            aria-hidden="true"
          ></span>
          {status}
          {#if lastReply && game.canPlay}
            <span class="visually-hidden">connect0 played column {lastReply.col + 1}</span>
          {/if}
        </p>
        <button
          class="raised"
          {@attach pushable}
          onclick={() => game.undo()}
          disabled={!game.canUndo}
        >
          <svg viewBox="0 0 20 20" aria-hidden="true">
            <path d="M7 4 3 8l4 4M3 8h9a4 4 0 0 1 0 8H9" />
          </svg>
          Undo
        </button>
      </div>
      <Duel chance={game.chance} />
    </section>

    <section>
      <h2>
        Strength
        <Info label="About strength">How many games it plays out before each move.</Info>
      </h2>
      <StrengthSlider bind:value={game.strength} />
    </section>

    <section class="toggles" aria-label="Hints">
      <div>
        <label><input type="checkbox" role="switch" bind:checked={showChances} />Win chances</label>
        <Info label="About win chances">
          The chance of winning with each column, for whoever's turn it is. Taller bars were
          explored more.
        </Info>
      </div>
      <div>
        <label>
          <input type="checkbox" role="switch" bind:checked={showPrediction} />Predicted moves
        </label>
        <Info label="About predicted moves">The next four moves it expects, in order.</Info>
      </div>
    </section>

    <section>
      <h2>New game</h2>
      <div class="buttons">
        <button class="raised" {@attach pushable} onclick={() => game.restart(true)}>
          <span class="token human" aria-hidden="true"></span>You start
        </button>
        <button class="raised" {@attach pushable} onclick={() => game.restart(false)}>
          <span class="token" aria-hidden="true"></span>It starts
        </button>
      </div>
    </section>
  </div>
</main>

<style>
  main {
    display: grid;
    gap: 1.5rem;
    max-width: 72rem;
    margin-inline: auto;
    padding: 1.25rem clamp(1rem, 4vw, 3rem) 3rem;
  }

  header {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  h1,
  .status {
    font-family: "Unbounded Variable", sans-serif;
    line-height: 1.1;
  }

  h1 {
    font-size: clamp(1.75rem, 5vw, 2.5rem);
    font-weight: 700;
    letter-spacing: -0.02em;
  }

  h2 {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-bottom: 0.625rem;
    font-size: 1rem;
    font-weight: 600;
  }

  .side {
    display: grid;
    align-content: start;
    gap: 2rem;
  }

  .score {
    display: grid;
    gap: 1.25rem;
  }

  .turn {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    max-width: 24rem;
  }

  .status {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    font-size: 1.5rem;
    font-weight: 600;
  }

  .token {
    flex: none;
    width: 1.125em;
    height: 1.125em;
    border: 0.34em solid var(--coral);
    border-radius: 50%;
  }

  .token.human {
    border-color: var(--yellow);
    background: var(--yellow);
  }

  .busy {
    animation: think 700ms ease-in-out infinite alternate;
  }

  @keyframes think {
    to {
      scale: 0.7;
    }
  }

  .toggles {
    display: grid;
    gap: 0.75rem;
  }

  .toggles div,
  label {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  label {
    font-weight: 600;
    cursor: pointer;
  }

  /* A switch with a disc for a knob. */
  input {
    appearance: none;
    flex: none;
    width: 3.25rem;
    height: 1.875rem;
    margin: 0;
    padding: 0.25rem;
    border-radius: 999px;
    background: var(--hole);
    cursor: pointer;
  }

  input::before {
    content: "";
    display: block;
    width: 1.375rem;
    height: 1.375rem;
    border-radius: 50%;
    background: var(--hole-target);
    transition:
      translate 250ms linear(0, 0.5 20%, 1.08 45%, 1.05 60%, 0.99 80%, 1),
      background-color 120ms;
  }

  input:checked::before {
    background: var(--yellow);
    translate: 1.375rem 0;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
  }

  /* Raised by `--lift`, which `pushable` animates to zero while held. */
  .raised {
    --lift: 5px;
    display: flex;
    align-items: center;
    gap: 0.5rem;
    min-height: 2.875rem;
    margin-bottom: 5px;
    padding: 0.5rem 1.125rem;
    border: 0;
    border-radius: 0.875rem;
    font: inherit;
    font-weight: 600;
    color: var(--text);
    background: var(--hole);
    box-shadow: 0 var(--lift) 0 var(--base);
    transform: translateY(calc(5px - var(--lift)));
    cursor: pointer;
  }

  .raised:hover:not(:disabled) {
    background: var(--hole-lit);
  }

  .raised:disabled {
    opacity: 0.45;
    /* Also stops the hover and press effects. */
    pointer-events: none;
  }

  svg {
    width: 1.25rem;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.25;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .visually-hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  @media (min-width: 60rem) {
    main {
      grid-template: "header side" auto "play side" 1fr / minmax(0, min(38rem, 80vh)) minmax(0, 1fr);
      column-gap: clamp(2.5rem, 6vw, 5rem);
      padding-top: 2.5rem;
    }

    header {
      grid-area: header;
    }

    .play {
      grid-area: play;
    }

    .side {
      grid-area: side;
      padding-top: 0.5rem;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .busy {
      animation: none;
    }

    input::before {
      transition: none;
    }
  }
</style>
