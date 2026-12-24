import type { Look } from "tisty-api";

export function wear(look: Look, root: HTMLElement = document.documentElement) {
  const said = { ...look.theme, teal: look.hues.teal, urgent: look.urgent, lift: look.lift };
  for (const [name, value] of Object.entries(said))
    root.style.setProperty(`--tisty-${name}`, value);
  root.dataset.theme = look.dark ? "dark" : "light";
  root.style.colorScheme = look.dark ? "dark" : "light";
  root.lang = look.language;
}
