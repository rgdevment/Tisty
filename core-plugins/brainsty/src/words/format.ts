import { language } from "./index.ts";

let cached: { for: string; day: Intl.DateTimeFormat } | null = null;

const days = (): Intl.DateTimeFormat => {
  const code = language();
  if (cached?.for !== code) {
    cached = {
      for: code,
      day: new Intl.DateTimeFormat(code, { weekday: "short", day: "numeric", month: "short" }),
    };
  }
  return cached.day;
};

export const numbered = (many: number): string => new Intl.NumberFormat(language()).format(many);

export const dayOf = (iso: string): string => days().format(new Date(iso));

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
