<script lang="ts">
  import { hover } from "motion";
  import type { Snippet } from "svelte";

  let { label, children }: { label: string; children: Snippet } = $props();

  const id = $props.id();
  const GAP = 8;
  const EDGE = 12;

  let button: HTMLButtonElement;
  let bubble: HTMLElement;

  function show() {
    bubble.showPopover();
    const anchor = button.getBoundingClientRect();
    const { width, height } = bubble.getBoundingClientRect();
    const centred = anchor.left + anchor.width / 2 - width / 2;
    const below = anchor.bottom + GAP;
    const fitsBelow = below + height + EDGE <= innerHeight;
    bubble.style.left = `${Math.max(EDGE, Math.min(centred, document.documentElement.clientWidth - width - EDGE))}px`;
    bubble.style.top = `${fitsBelow ? below : anchor.top - GAP - height}px`;
  }

  function hide() {
    bubble.hidePopover();
  }

  function showOnHover(element: HTMLElement) {
    return hover(element, () => {
      show();
      return hide;
    });
  }
</script>

<button
  bind:this={button}
  type="button"
  aria-label={label}
  aria-describedby={id}
  onclick={show}
  onfocus={() => button.matches(":focus-visible") && show()}
  onblur={hide}
  {@attach showOnHover}
>
  <svg viewBox="0 0 20 20" aria-hidden="true">
    <circle cx="10" cy="10" r="8.75" />
    <path d="M10 9v5M10 6v.01" />
  </svg>
</button>
<span bind:this={bubble} {id} class="bubble" popover="auto" role="tooltip">
  {@render children()}
</span>

<style>
  button {
    position: relative;
    display: inline-grid;
    flex: none;
    width: 1.25rem;
    height: 1.25rem;
    padding: 0;
    border: 0;
    border-radius: 50%;
    color: var(--text-soft);
    background: none;
    cursor: help;
  }

  /* A comfortable touch target around the small icon. */
  button::after {
    content: "";
    position: absolute;
    inset: -0.625rem;
  }

  button:hover {
    color: var(--text);
  }

  svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
  }

  .bubble {
    position: fixed;
    inset: auto;
    max-width: min(17rem, calc(100vw - 1.5rem));
    margin: 0;
    padding: 0.75rem 1rem;
    border: 0;
    border-radius: 0.75rem;
    font-family: "Instrument Sans Variable", system-ui, sans-serif;
    font-size: 0.9375rem;
    font-weight: 450;
    line-height: 1.45;
    letter-spacing: normal;
    color: var(--hole);
    background: var(--text);
  }
</style>
