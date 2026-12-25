import type { Look } from "tisty-api";

const dashed = (name: string) => name.replace(/[A-Z]/g, (one) => `-${one.toLowerCase()}`);

/** Puts what Tisty wears now on the page, as the `--tisty-*` that look.css reads. */
export function wear(look: Look, root: HTMLElement = document.documentElement): void {
  const { theme, hues, dark, language, size, ...rest } = look;
  const said = new Map<string, string>(Object.entries(theme));
  for (const [hue, color] of Object.entries(hues)) said.set(`hue-${hue}`, color);
  for (const [name, value] of Object.entries(rest)) said.set(name, String(value));
  if (size) said.set("size", `${size}px`);
  for (const [name, value] of said) {
    if (value) root.style.setProperty(`--tisty-${dashed(name)}`, value);
  }
  root.dataset.theme = dark ? "dark" : "light";
  root.style.colorScheme = dark ? "dark" : "light";
  root.lang = language;
}
