/** Whether it runs on a Mac, for a shortcut that is another one there. */
export const onMac = (): boolean => /mac/i.test(navigator.userAgent);

/** Whether the key of the shortcuts is down: Command on a Mac, and Ctrl elsewhere. */
export const modKey = ({
  metaKey,
  ctrlKey,
}: Pick<KeyboardEvent, "metaKey" | "ctrlKey">): boolean => (onMac() ? metaKey : ctrlKey);

/** Whether the key is choosing a word still being composed, as in Japanese: its Enter sends nothing. On a Mac only the old code tells it. */
export const isComposed = ({
  isComposing,
  keyCode,
}: Pick<KeyboardEvent, "isComposing" | "keyCode">): boolean => isComposing || keyCode === 229;

/** The letter of a shortcut, by its place on the keyboard when the key writes one of another alphabet. */
export const letterOf = ({
  key,
  code,
  altKey,
}: Pick<KeyboardEvent, "key" | "code" | "altKey">): string => {
  if (/^[a-z]$/i.test(key)) return key.toLowerCase();
  if (altKey || !/^[\p{L}\p{M}]$/u.test(key) || /\p{Script=Latin}/u.test(key)) return "";
  return (/^Key([A-Z])$/.exec(code)?.[1] ?? "").toLowerCase();
};
