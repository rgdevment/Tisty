const onMac = /Mac|iPhone|iPad/.test(navigator.userAgent);

type Pressed = Pick<KeyboardEvent, "key" | "code" | "ctrlKey" | "metaKey">;

export const modKey = (event: Pressed): boolean => (onMac ? event.metaKey : event.ctrlKey);

// A letter read from the key when it writes one, and from its place on the keyboard otherwise.
export const letterOf = (event: Pressed): string => {
  if (/^[a-z]$/i.test(event.key)) return event.key.toLowerCase();
  return (/^Key([A-Z])$/.exec(event.code)?.[1] ?? "").toLowerCase();
};
