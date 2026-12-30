import { animate, press } from "motion";
import type { TransitionConfig } from "svelte/transition";
import { ROWS } from "./engine/engine.ts";

const GRAVITY = 75; // cells per second squared
const BOUNCE = 0.32; // speed kept after hitting the floor

// These curves are exact parabolas, so falling looks like constant gravity.
const FALL = [1 / 3, 0, 2 / 3, 1 / 3] as const;
const RISE = [1 / 3, 2 / 3, 2 / 3, 1] as const;

export const SPRING = { type: "spring", visualDuration: 0.3, bounce: 0.35 } as const;

function prefersReducedMotion(): boolean {
  return matchMedia("(prefers-reduced-motion: reduce)").matches;
}

function fallTime(cells: number): number {
  return Math.sqrt((2 * cells) / GRAVITY);
}

/** An offset above the resting place. */
function y(cells: number): string {
  return `${-100 * cells}%`;
}

/** Drops a disc from above the board, lets it bounce, and nudges its column. */
export function dropIn(row: number) {
  return (disc: HTMLElement) => {
    if (prefersReducedMotion()) {
      return;
    }
    const height = ROWS - row;
    const fall = fallTime(height);
    const firstHop = 2 * fall * BOUNCE;
    const secondHop = firstHop * BOUNCE;
    const duration = fall + firstHop + secondHop;

    const drop = animate(
      disc,
      { y: [y(height), y(0), y(height * BOUNCE ** 2), y(0), y(height * BOUNCE ** 4), y(0)] },
      {
        duration,
        times: [
          0,
          fall,
          fall + firstHop / 2,
          fall + firstHop,
          fall + firstHop + secondHop / 2,
          duration,
        ].map((time) => time / duration),
        ease: [FALL, RISE, FALL, RISE, FALL].map((curve) => [...curve]),
      },
    );
    const slot = disc.closest(".slot");
    const nudge = slot && animate(slot, { y: [0, 4, 0] }, { delay: fall, duration: 0.16 });

    return () => {
      drop.stop();
      nudge?.complete();
    };
  };
}

/** Discs fall out of the bottom for a new game and go back up when undone. */
export function leave(
  _: HTMLElement,
  { row, col, cleared }: { row: number; col: number; cleared: () => boolean },
): TransitionConfig {
  if (prefersReducedMotion()) {
    return { duration: 0 };
  }
  const down = cleared();
  const cells = down ? row + 1 : row - ROWS;
  return {
    duration: fallTime(Math.abs(cells)) * 1000,
    delay: down ? col * 25 : 0,
    css: (_t, gone) => `transform: translateY(${cells * 100 * gone ** 2}%)`,
  };
}

/** Pulses a winning disc once the last one has landed. */
export function celebrate(order: number) {
  return (disc: HTMLElement) => {
    if (prefersReducedMotion()) {
      return;
    }
    const pulse = animate(
      disc,
      { scale: [1, 0.6, 1] },
      { delay: 0.55 + order * 0.09, duration: 0.45, ease: "easeInOut" },
    );
    return () => pulse.complete();
  };
}

/** Pushes a raised button down onto its base while it is held. */
export function pushable(button: HTMLElement) {
  return press(button, () => {
    const instant = prefersReducedMotion() ? { duration: 0 } : { duration: 0.06 };
    animate(button, { "--lift": "0px" }, instant);
    return () => {
      animate(button, { "--lift": "5px" }, prefersReducedMotion() ? instant : SPRING);
    };
  });
}

/** Springs a CSS variable on `element` to a new value. */
export function springTo(element: HTMLElement, variable: `--${string}`, value: string): void {
  animate(element, { [variable]: value }, prefersReducedMotion() ? { duration: 0 } : SPRING);
}
