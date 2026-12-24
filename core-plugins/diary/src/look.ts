import type { Look } from "tisty-api";

export function wear(look: Look, root: HTMLElement = document.documentElement) {
  for (const [name, said] of Object.entries(look.theme))
    root.style.setProperty(`--tisty-${name}`, said);
  root.style.setProperty("--tisty-urgent", look.urgent);
  root.dataset.theme = look.dark ? "dark" : "light";
  root.style.colorScheme = look.dark ? "dark" : "light";
  root.lang = look.language;
}
