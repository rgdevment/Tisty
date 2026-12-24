import type { Look } from "tisty-api";

const dashed = (name: string) => name.replace(/[A-Z]/g, (one) => `-${one.toLowerCase()}`);

/** Puts what Tisty wears now on the page, as the `--tisty-*` that look.css reads. */
export function wear(look: Look, root: HTMLElement = document.documentElement): void {
  const { theme, hues, dark, language, size, ...rest } = look;
  const said: Record<string, string> = { ...theme };
  for (const [hue, color] of Object.entries(hues)) said[`hue-${hue}`] = color;
  for (const [name, value] of Object.entries(rest)) said[name] = String(value);
  if (size) said.size = `${size}px`;
  for (const [name, value] of Object.entries(said)) {
    if (value) root.style.setProperty(`--tisty-${dashed(name)}`, value);
  }
  root.dataset.theme = dark ? "dark" : "light";
  root.style.colorScheme = dark ? "dark" : "light";
  root.lang = language;
}
