import type { Refusal } from "tisty-api";

/** Why Tisty refused something, as a person reads it: in the words given for that reason, or in Tisty's own. */
export type Why = (
  error: unknown,
  reasons?: Readonly<Partial<Record<Refusal, string>>>,
) => string | undefined;
