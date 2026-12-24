type Typed = { readonly key: string; readonly code: string; readonly altKey: boolean };
type Pressed = { readonly metaKey: boolean; readonly ctrlKey: boolean };

const apple = typeof navigator !== "undefined" && navigator.userAgent.includes("Macintosh");

export const modKey = (event: Pressed): boolean => event.metaKey || (!apple && event.ctrlKey);

export const shortcut = (key: string): string => (apple ? `⌘${key}` : `Ctrl+${key}`);

const writesLetter = (event: Typed): boolean => !event.altKey && /^[\p{L}\p{M}]$/u.test(event.key);

export const letterOf = (event: Typed): string => {
  if (/^[a-z]$/i.test(event.key)) return event.key.toLowerCase();
  if (!writesLetter(event) || /\p{Script=Latin}/u.test(event.key)) return "";
  return (/^Key([A-Z])$/.exec(event.code)?.[1] ?? "").toLowerCase();
};
