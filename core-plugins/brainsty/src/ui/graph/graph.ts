import { layOut } from "../../core/laying-out.ts";
import type { Network } from "../../core/network.ts";
import { edgesOf, seeded, weightsOf } from "../../core/settling.ts";
import { brainShaped } from "../../core/shape.ts";
import { curvesOn } from "./curves.ts";
import { drawNetwork, type HueOf } from "./drawing.ts";
import { iconsOn } from "./icons.ts";
import { livingOn, type Motions } from "./living.ts";
import { nodeLook, paletteNow } from "./looks.ts";
import { overlaysOn } from "./overlays.ts";
import { turnedByHand } from "./turning.ts";
import { type Walk, walker } from "./walking.ts";

/** How the graph starts, and what it asks each time it draws. */
export interface Drawn {
  readonly hueOf: HueOf;
  /** Whether a folder holds what Tisty keeps for the agents. */
  readonly isOutside: (group: string) => boolean;
  readonly pictures: { shows(id: string): boolean; urlOf(id: string): Promise<string> };
  readonly guesses: boolean;
  readonly motions: Motions;
  /** When the view began to open, on the clock of the page. */
  readonly openedAt: number;
}

/** What the person does on the graph. */
export interface Touch {
  picked(): number | null;
  hidden(): readonly boolean[];
  pick(node: number): void;
  clear(): void;
  open(node: number): void;
  find(): void;
}

export interface Graph {
  hide(hidden: readonly boolean[]): void;
  /** Lights a node with those around it and those alike, or everything again. */
  light(picked: number | null, alike: readonly number[]): void;
  showGuesses(shown: boolean): void;
  move(travel: boolean, spin: boolean): void;
  focus(node: number): void;
  /** Paints again with the colours of now, without laying the network out again. */
  recolour(): void;
  cost(): { ms: number; fps: number };
  stop(): void;
}

/** Draws the network on a canvas, and keeps it alive until it is stopped. */
export function graphOn(into: HTMLElement, network: Network, how: Drawn, touch: Touch): Graph {
  const { hueOf, pictures } = how;
  const { nodes, edges } = network;
  const isOutside = (group?: string | null) => (group ? how.isOutside(group) : false);
  const spots = seeded(nodes);
  const shaped = brainShaped(spots);
  // Laid out while the canvas is built; what it tells is heard only once this whole function is over.
  const stopLaying = layOut(
    { ...spots, edges: edgesOf(edges), weights: weightsOf(edges) },
    (step) => {
      const placed = brainShaped(step);
      drawn.place(placed);
      overlays.reshape(placed);
      curves.reshape(placed);
      if (!step.done) return;
      living.ready();
      into.dataset.laidMs = String(Math.round(step.ms));
      into.dataset.iterations = String(step.iterations);
    },
  );

  let palette = paletteNow();
  const { fontFamily } = getComputedStyle(into);
  const drawn = drawNetwork(into, network, shaped, hueOf, palette, fontFamily, isOutside);
  const curves = curvesOn(into, drawn, network, palette);
  curves.show(how.guesses);
  curves.reshape(shaped);
  const overlays = overlaysOn(into, drawn, network, hueOf, palette, pictures);
  overlays.reshape(shaped);
  const colourOf = (node: number) => {
    const one = nodes[node];
    return nodeLook(one, hueOf(one.group), palette, 0, isOutside(one.group)).color;
  };
  const icons = iconsOn(into, drawn, network, colourOf, pictures.shows);
  const living = livingOn(into, drawn, network, colourOf, { motions: how.motions });
  const stopTurning = turnedByHand(into, living.turnBy);
  into.dataset.drawnMs = String(Math.round(performance.now() - how.openedAt));

  const stopHeeding = drawn.heed({ pick: touch.pick, open: touch.open, clear: touch.clear });
  const walk: Walk = {
    ...touch,
    pick: (node) => {
      touch.pick(node);
      drawn.focus(node);
    },
  };
  const keyed = walker(drawn, nodes.length, network.near ?? undefined, walk);
  window.addEventListener("keydown", keyed);

  return {
    hide(hidden) {
      drawn.hide(hidden);
      overlays.sift(hidden);
      curves.sift(hidden);
      icons.sift(hidden);
      living.sift(hidden);
    },
    light(picked, alike) {
      const lit = picked === null ? null : new Set([picked, ...drawn.beside(picked), ...alike]);
      drawn.light(lit, picked);
      icons.light(lit);
      curves.pick(picked);
      living.hold(picked !== null);
    },
    showGuesses: curves.show,
    move(travel, spin) {
      living.travel(travel);
      living.spin(spin);
    },
    focus: drawn.focus,
    recolour() {
      palette = paletteNow();
      drawn.retheme(palette);
      overlays.retheme(palette);
      curves.retheme(palette);
      icons.retheme();
    },
    cost: living.measured,
    stop() {
      stopLaying();
      stopHeeding();
      window.removeEventListener("keydown", keyed);
      overlays.stop();
      curves.stop();
      icons.stop();
      stopTurning();
      living.stop();
      drawn.kill();
    },
  };
}
