import type { Word, Words } from "./index.ts";

const WHY: Readonly<Record<string, Word>> = {
  "agents-off": "whyClosed",
  locked: "whyLocked",
  changed: "whyChanged",
  unfit: "whyUnfit",
  denied: "whyDenied",
  missing: "whyMissing",
  busy: "whyBusy",
  full: "whyBusy",
  timeout: "whyLate",
};

/** The card's own sentence for a refusal, for when Tisty sends none. */
export const whyNot = ({ t }: Words, problem: unknown): string =>
  t((problem instanceof Error && WHY[problem.message]) || "whyLost");
