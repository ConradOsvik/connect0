<script lang="ts">
  import { springTo } from "./motion.ts";

  let { chance }: { chance: number } = $props();

  let you = $derived(Math.round(chance * 100));
  let bar: HTMLElement;

  $effect(() => {
    springTo(bar, "--you", String(chance));
  });
</script>

<div class="duel" role="img" aria-label="Chance of winning: you {you}%, connect0 {100 - you}%">
  <span class="numbers"><span>{you}%</span><span>{100 - you}%</span></span>
  <span class="bar" bind:this={bar}></span>
</div>

<style>
  .duel {
    max-width: 24rem;
  }

  .numbers {
    display: flex;
    justify-content: space-between;
    font-family: "Unbounded Variable", sans-serif;
    font-size: 1.125rem;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    color: var(--yellow);
  }

  .numbers span:last-child {
    color: var(--coral);
  }

  .bar {
    --you: 0.5;
    /* Runs past both ends, so a decided game fills the whole bar. */
    --split: calc(var(--you) * (100% + 1.5rem) - 0.75rem);
    display: block;
    height: 1.25rem;
    margin-top: 0.375rem;
    border-radius: 999px;
    background: linear-gradient(
      100deg,
      var(--yellow) calc(var(--split) - 0.1875rem),
      var(--board) calc(var(--split) - 0.1875rem) calc(var(--split) + 0.1875rem),
      var(--coral) calc(var(--split) + 0.1875rem)
    );
  }
</style>
