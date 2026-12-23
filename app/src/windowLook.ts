import { keepTranslucent, settings } from "./core";
import { stored, useStored } from "./stored";

export const LOOKS = ["harmony", "serene", "symmetry"] as const;
export const TONES = ["cool", "neutral", "warm"] as const;
export const RIGHT_BARS = ["tabs", "whole", "rail"] as const;

// A choice is shown in Settings once the window obeys it.
export const OFFERED = { rightBar: false, translucent: false };

export type WindowLook = (typeof LOOKS)[number];
export type Tone = (typeof TONES)[number];
export type RightBar = (typeof RIGHT_BARS)[number];

export interface Dress {
  look: WindowLook;
  /** Null until the person picks one: the look brings its own. */
  tone: Tone | null;
  rightBar: RightBar;
  translucent: boolean;
}

const OWN_TONE: Record<WindowLook, Tone> = {
  harmony: "cool",
  serene: "warm",
  symmetry: "neutral",
};

const oneOf = <T extends string>(all: readonly T[], said: unknown): T | null =>
  all.find((one) => one === said) ?? null;

const kept = stored<Dress>("tisty.windowLook", (said) => ({
  look: oneOf(LOOKS, said.look) ?? "harmony",
  tone: oneOf(TONES, said.tone),
  rightBar: oneOf(RIGHT_BARS, said.rightBar) ?? "tabs",
  translucent: said.translucent !== false,
}));

export const dressNow = (): Dress => kept.current();
export const useDress = (): Dress => useStored(kept);

export const toneOf = (dress: Pick<Dress, "look" | "tone">): Tone =>
  dress.tone ?? OWN_TONE[dress.look];

const change = (next: Partial<Dress>) => kept.put({ ...dressNow(), ...next });

export const chooseLook = (look: WindowLook) => change({ look });
export const chooseTone = (tone: Tone | null) => change({ tone });
export const chooseRightBar = (rightBar: RightBar) => change({ rightBar });

// Rust reads this one before there is a page, so its config holds the truth and the page a copy to paint with at once.
const translucencyIs = (translucent: boolean) => {
  if (translucent !== dressNow().translucent) change({ translucent });
};

export const chooseTranslucent = (on: boolean): Promise<void> =>
  keepTranslucent(on).then(translucencyIs);

export const translucencyMatched = (): Promise<void> =>
  settings()
    .then((now) => {
      if (typeof now?.translucent === "boolean") translucencyIs(now.translucent);
    })
    .catch(() => undefined);

export const wearLook = (root: HTMLElement = document.documentElement) => {
  const dress = dressNow();
  root.dataset.look = dress.look;
  root.dataset.tone = toneOf(dress);
  root.dataset.rightBar = dress.rightBar;
  root.dataset.translucent = dress.translucent ? "on" : "off";
};

export const followLook = (root: HTMLElement = document.documentElement): (() => void) => {
  const wear = () => wearLook(root);
  wear();
  return kept.subscribe(wear);
};
