<script lang="ts">
  import { springTo } from "./motion.ts";

  interface Props {
    /** Index into `levels`. */
    value: number;
    levels: Array<number>;
    label: string;
    /** What the numbers count, for screen readers. */
    unit: string;
  }

  let { value = $bindable(), levels, label, unit }: Props = $props();

  const full = new Intl.NumberFormat("en");
  const short = new Intl.NumberFormat("en", { notation: "compact" });

  let track: HTMLElement;

  $effect(() => {
    springTo(track, "--progress", String(value / (levels.length - 1)));
  });
</script>

<div class="slider" bind:this={track}>
  <div class="track">
    <span class="fill"></span>
    {#each levels as level, index (level)}
      <span class="notch" style:--at={index / (levels.length - 1)}></span>
    {/each}
    <span class="thumb"></span>
  </div>
  <input
    type="range"
    min="0"
    max={levels.length - 1}
    bind:value
    aria-label={label}
    aria-valuetext="{full.format(levels[value])} {unit}"
  />
  <div class="scale" aria-hidden="true">
    {#each levels as level, index (level)}
      <span class={{ current: index === value }} style:--at={index / (levels.length - 1)}>
        {short.format(level)}
      </span>
    {/each}
  </div>
</div>

<style>
  .slider {
    --thumb: 2.5rem;
    /* Matches the default level until the first animation runs. */
    --progress: 0.5;
    position: relative;
    max-width: 24rem;
  }

  .track {
    position: relative;
    height: var(--thumb);
  }

  .track::before,
  .fill {
    content: "";
    position: absolute;
    inset-block: 0.625rem;
    left: 0;
    width: 100%;
    border-radius: 999px;
    background: var(--hole);
  }

  .fill {
    width: calc(var(--thumb) / 2 + var(--progress) * (100% - var(--thumb)));
    background: var(--coral);
  }

  .notch,
  .thumb,
  .scale span {
    position: absolute;
    left: calc(var(--thumb) / 2 + var(--at) * (100% - var(--thumb)));
    translate: -50% 0;
  }

  .notch {
    top: calc(50% - 0.1875rem);
    width: 0.375rem;
    height: 0.375rem;
    border-radius: 50%;
    background: var(--board);
  }

  /* The engine's own disc, so the slider reads as its level. */
  .thumb {
    --at: var(--progress);
    width: var(--thumb);
    height: var(--thumb);
    border: 0.8125rem solid var(--coral);
    border-radius: 50%;
    background: var(--hole);
    box-shadow: 0 0 0 0.25rem var(--board);
    transition: scale 150ms;
  }

  input {
    position: absolute;
    inset: 0 0 auto;
    width: 100%;
    height: var(--thumb);
    margin: 0;
    opacity: 0;
    cursor: grab;
  }

  input:active {
    cursor: grabbing;
  }

  .slider:has(input:hover) .thumb {
    scale: 1.08;
  }

  .slider:has(input:active) .thumb {
    scale: 0.92;
  }

  .slider:has(input:focus-visible) .thumb {
    outline: 3px solid var(--text);
    outline-offset: 0.25rem;
  }

  .scale {
    position: relative;
    height: 1.5rem;
    margin-top: 0.25rem;
    font-size: 0.875rem;
    color: var(--text-soft);
  }

  .scale .current {
    font-weight: 700;
    color: var(--text);
  }
</style>
