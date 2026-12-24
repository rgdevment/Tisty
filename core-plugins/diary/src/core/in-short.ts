// Tisty shows no reason of a capture longer than this.
const LONGEST_REASON = 200;

/** The whole sentences of a reason that fit in the quick capture, or null when not even the first does. */
export function inShort(reason: string): string | null {
  if (reason.length <= LONGEST_REASON) return reason;
  const end = reason.lastIndexOf(". ", LONGEST_REASON - 1);
  return end < 0 ? null : reason.slice(0, end + 1);
}
