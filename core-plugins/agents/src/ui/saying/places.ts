const NAMED = /^\{(?:(home|wsl)|env:(\w+)|other)\}(?:\/(.*))?$/s;

const from = (path: string): readonly string[] => {
  const [, own, variable, rest = ""] = NAMED.exec(path) ?? [];
  if (own) return ["~", rest];
  if (variable) return [variable, rest];
  // The mark of its folder only tells it from another, and says nothing to the person.
  return path.startsWith("{other}/") ? ["…", rest.slice(rest.indexOf("/") + 1)] : [path, ""];
};

/** A place as the person reads it: their own folder as ~, and one moved by a variable under its name. */
export const placeSaid = (path: string): string => from(path).filter(Boolean).join("/");

/** The same with the slashes of this system, as the rest of Tisty writes a file. */
export const fileSaid = (path: string): string =>
  navigator.userAgent.includes("Windows") ? placeSaid(path).replaceAll("/", "\\") : placeSaid(path);
