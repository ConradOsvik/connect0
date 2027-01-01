<script lang="ts">
  import { onMount } from "svelte";
  import Board from "#lib/Board.svelte";
  import Duel from "#lib/Duel.svelte";
  import { Game, HINT_SIMULATIONS, LEVELS } from "#lib/game.svelte.ts";
  import Info from "#lib/Info.svelte";
  import LevelSlider from "#lib/LevelSlider.svelte";
  import { pushable } from "#lib/motion.ts";

  const SITE = "https://connect0.osvik.dev";
  const REPOSITORY = "https://github.com/ConradOsvik/connect0";
  const DESCRIPTION = "Play Connect 4 against an AI that learned by playing against itself.";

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
      return game.humanWon ? "You win" : "AI wins";
    }
    return game.humanToMove ? "Your turn" : "Thinking";
  });

  /** Whose disc to show next to the status. */
  let yours = $derived(game.over ? game.humanWon : game.humanToMove);
  let lastReply = $derived(game.discs.findLast((disc) => !disc.human));
</script>

<svelte:head>
  <title>ConnectZero</title>
  <meta name="description" content={DESCRIPTION} />
  <link rel="canonical" href="{SITE}/" />
  <meta property="og:type" content="website" />
  <meta property="og:url" content="{SITE}/" />
  <meta property="og:title" content="ConnectZero" />
  <meta property="og:description" content={DESCRIPTION} />
  <meta property="og:image" content="{SITE}/share.png" />
  <meta property="og:image:width" content="1200" />
  <meta property="og:image:height" content="630" />
  <meta property="og:image:alt" content="A finished game of Connect 4, won by the AI" />
  <meta name="twitter:card" content="summary_large_image" />
</svelte:head>

<main>
  <header>
    <h1>ConnectZero</h1>
    <Info label="About ConnectZero">
      Play Connect 4 against an AI that learned by playing against itself. Inspired by AlphaZero,
      DeepMind's chess and Go AI.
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
            <span class="visually-hidden">AI played column {lastReply.col + 1}</span>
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

    <section class="opponent">
      <div>
        <h2 id="opponent">Opponent</h2>
        <div class="choice" role="radiogroup" aria-labelledby="opponent">
          <label>
            <input type="radio" value="network" bind:group={game.opponent} />Neural network
          </label>
          <label>
            <input type="radio" value="search" bind:group={game.opponent} />Plain search
          </label>
        </div>
      </div>
      <div>
        {#if game.opponent === "network"}
          <h2>
            Training
            <Info label="About training">
              How much the AI has practiced. Each round is about 700 games against itself. At 0, it
              has never practiced.
            </Info>
          </h2>
          <LevelSlider
            bind:value={game.level}
            levels={LEVELS.network}
            label="Training"
            unit="rounds of practice"
          />
        {:else}
          <h2>
            Simulated games
            <Info label="About simulated games">
              This AI has no training. It tries out moves by playing random games from the current
              position. More games make it stronger.
            </Info>
          </h2>
          <LevelSlider
            bind:value={game.level}
            levels={LEVELS.search}
            label="Simulated games"
            unit="simulated games per move"
          />
        {/if}
      </div>
    </section>

    <section class="toggles" aria-label="Hints">
      <div>
        <label><input type="checkbox" role="switch" bind:checked={showChances} />Win chances</label>
        <Info label="About win chances">
          Your chance of winning with each column, always estimated by plain search with
          {HINT_SIMULATIONS.toLocaleString("en")} simulated games. A taller bar means that move was
          tested more. On the AI's turn, you see the AI's estimates.
        </Info>
      </div>
      <div>
        <label>
          <input type="checkbox" role="switch" bind:checked={showPrediction} />Predicted moves
        </label>
        <Info label="About predicted moves">Shows how the next four moves will probably go.</Info>
      </div>
    </section>

    <section>
      <h2>New game</h2>
      <div class="buttons">
        <button class="raised" {@attach pushable} onclick={() => game.restart(true)}>
          <span class="token human" aria-hidden="true"></span>You start
        </button>
        <button class="raised" {@attach pushable} onclick={() => game.restart(false)}>
          <span class="token" aria-hidden="true"></span>AI starts
        </button>
      </div>
    </section>

    <a class="source" href={REPOSITORY}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path
          d="M15 22v-4a4.8 4.8 0 0 0-1-3.5c3 0 6-2 6-5.5.08-1.25-.27-2.48-1-3.5.28-1.15.28-2.35 0-3.5 0 0-1 0-3 1.5-2.64-.5-5.36-.5-8 0C6 2 5 2 5 2c-.3 1.15-.3 2.35 0 3.5A5.4 5.4 0 0 0 4 9c0 3.5 3 5.5 6 5.5a4.8 4.8 0 0 0-1 3.5v4M9 18c-4.51 2-5-2-7-2"
        />
      </svg>
      View on GitHub
    </a>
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

  .opponent {
    display: grid;
    gap: 1.25rem;
  }

  .choice {
    display: flex;
    padding: 0.25rem;
    border-radius: 0.875rem;
    background: var(--hole);
  }

  .choice label {
    flex: 1;
    padding: 0.5rem;
    border-radius: 0.625rem;
    font-weight: 600;
    text-align: center;
    color: var(--text-soft);
    cursor: pointer;
  }

  .choice label:hover {
    color: var(--text);
  }

  .choice label:has(:checked) {
    color: var(--base);
    background: var(--coral);
  }

  .choice label:has(:focus-visible) {
    outline: 3px solid var(--text);
    outline-offset: 3px;
  }

  .choice input {
    position: absolute;
    opacity: 0;
  }

  .toggles {
    display: grid;
    gap: 0.75rem;
  }

  .toggles div,
  .toggles label {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .toggles label {
    font-weight: 600;
    cursor: pointer;
  }

  /* A switch with a disc for a knob. */
  .toggles input {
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

  .toggles input::before {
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

  .toggles input:checked::before {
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

  .source {
    display: flex;
    align-items: center;
    justify-self: start;
    gap: 0.5rem;
    padding-block: 0.5rem;
    border-radius: 0.25rem;
    font-weight: 600;
    text-decoration: none;
    color: var(--text-soft);
  }

  .source:hover {
    color: var(--text);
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

  @media (min-width: 30rem) {
    .side {
      max-width: 24rem;
    }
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

    .toggles input::before {
      transition: none;
    }
  }
</style>
