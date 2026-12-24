type Pressed = Pick<KeyboardEvent, "key" | "code">;

// A letter read from the key when it writes one, and from its place on the keyboard otherwise.
export const letterOf = (event: Pressed): string => {
  if (/^[a-z]$/i.test(event.key)) return event.key.toLowerCase();
  return (/^Key([A-Z])$/.exec(event.code)?.[1] ?? "").toLowerCase();
};
