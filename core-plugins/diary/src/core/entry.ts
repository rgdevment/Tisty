/** The longest note Tisty takes, in characters. */
export const NOTE_AT_MOST = 140;
const DAY_AT_MOST = 200_000;

export interface Entry {
  readonly text: string;
  /** Whether it is a short note stuck beside the day, and not words of the day. */
  readonly note: boolean;
}

/** Whether it is past what Tisty takes, which counts each character once however it is written. */
export const isTooLong = ({ text, note }: Entry): boolean =>
  [...text].length > (note ? NOTE_AT_MOST : DAY_AT_MOST);

export const onOneLine = (text: string): string => text.replace(/\s*\n\s*/g, " ");

/** What is left to keep once `sent` was: all that is there now when it no longer starts as it did. */
export const leftAfter = (sent: string, now: string): string =>
  now.startsWith(sent) ? now.slice(sent.length).trimStart() : now;
