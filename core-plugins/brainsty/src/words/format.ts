import { fill, language, type Word } from "./index.ts";

let cached: { for: string; day: Intl.DateTimeFormat; dated: Intl.DateTimeFormat } | null = null;

const days = () => {
  const code = language();
  if (cached?.for !== code) {
    const said = { weekday: "short", day: "numeric", month: "short" } as const;
    cached = {
      for: code,
      day: new Intl.DateTimeFormat(code, said),
      dated: new Intl.DateTimeFormat(code, { ...said, year: "numeric" }),
    };
  }
  return cached;
};

/** The word that goes with a number: the first with one, the other with the rest. */
export const wordFor = (many: number, [one, more]: readonly [Word, Word]): Word =>
  new Intl.PluralRules(language()).select(many) === "one" ? one : more;

/** «1 node», «2 nodes»: how many there are, with its word. */
export const counted = (many: number, words: readonly [Word, Word]): string =>
  fill(wordFor(many, words), numbered(many));
export const NODES = ["brainstyNode", "brainstyNodes"] as const;
export const WORDS = ["brainstyWord", "brainstyWords"] as const;
export const TIES = ["brainstyTie", "brainstyTies"] as const;

export const numbered = (many: number): string => new Intl.NumberFormat(language()).format(many);

/** A day, with its year when it is not this one. */
export const dayOf = (iso: string): string => {
  const at = new Date(iso);
  const isThisYear = at.getFullYear() === new Date().getFullYear();
  return days()[isThisYear ? "day" : "dated"].format(at);
};

// Every size Tisty shows is weighed by the same rule.
export const weigh = (bytes: number): string => {
  if (!Number.isFinite(bytes)) return "—";
  const units = ["B", "kB", "MB", "GB", "TB"];
  let step = 0;
  let left = Math.max(0, bytes);
  while (left >= 1000 && step < units.length - 1) {
    left /= 1000;
    step += 1;
  }
  if (step === 0) return `${Math.round(left)} ${units[step]}`;
  // Rounding to one decimal can reach the next unit, and «1000.0 kB» reads a step behind.
  if (Number(left.toFixed(1)) >= 1000 && step < units.length - 1) {
    left /= 1000;
    step += 1;
  }
  return `${left.toFixed(1)} ${units[step]}`;
};
