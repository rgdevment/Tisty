import { keepTranslucent, settings } from "./core";
import { stored, useStored } from "./stored";

export const LOOKS = ["harmony", "serene", "symmetry", "classic"] as const;
export const TONES = ["cool", "neutral", "warm"] as const;
export const RIGHT_BARS = ["tabs", "whole", "rail"] as const;

// A choice is shown in Settings once the window obeys it.
export const OFFERED = { rightBar: true };

export type WindowLook = (typeof LOOKS)[number];
export type Tone = (typeof TONES)[number];
export type RightBar = (typeof RIGHT_BARS)[number];

export interface Dress {
  look: WindowLook;
  /** Null until the person picks one: the look brings its own, and Classic has none. */
  tone: Tone | null;
  rightBar: RightBar;
  translucent: boolean;
}

const OWN_TONE: Record<WindowLook, Tone | null> = {
  harmony: "cool",
  serene: "warm",
  symmetry: "neutral",
  classic: null,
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

export const toneOf = (dress: Pick<Dress, "look" | "tone">): Tone | null =>
  OWN_TONE[dress.look] && (dress.tone ?? OWN_TONE[dress.look]);

export const letsThrough = (look: WindowLook): boolean => look !== "classic";

const seenThrough = (dress: Dress): boolean => letsThrough(dress.look) && dress.translucent;

const change = (next: Partial<Dress>) => kept.put({ ...dressNow(), ...next });

// The core lays the material before there is a page, so it is told what the look allows and the page keeps the choice.
export const chooseLook = (look: WindowLook): Promise<void> => {
  const before = seenThrough(dressNow());
  change({ look });
  const now = seenThrough(dressNow());
  if (now === before) return Promise.resolve();
  return keepTranslucent(now).then(
    () => undefined,
    () => {
      if (now) translucencyIs(false);
    },
  );
};
export const chooseTone = (tone: Tone | null) => change({ tone });
export const chooseRightBar = (rightBar: RightBar) => change({ rightBar });

const translucencyIs = (translucent: boolean) => {
  if (translucent !== dressNow().translucent) change({ translucent });
};

export const chooseTranslucent = (on: boolean): Promise<void> =>
  keepTranslucent(on).then(translucencyIs);

export const translucencyMatched = (): Promise<void> =>
  settings()
    .then((now) => {
      if (typeof now?.translucent !== "boolean") return;
      if (letsThrough(dressNow().look)) return translucencyIs(now.translucent);
      if (now.translucent) return keepTranslucent(false).then(() => undefined);
    })
    .catch(() => undefined);

export const wearLook = (root: HTMLElement = document.documentElement) => {
  const dress = dressNow();
  root.dataset.look = dress.look;
  const tone = toneOf(dress);
  if (tone) root.dataset.tone = tone;
  else delete root.dataset.tone;
  root.dataset.rightBar = dress.rightBar;
  root.dataset.translucent = seenThrough(dress) ? "on" : "off";
};

export const followLook = (root: HTMLElement = document.documentElement): (() => void) => {
  const wear = () => wearLook(root);
  wear();
  return kept.subscribe(wear);
};
