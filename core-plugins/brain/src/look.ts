import type { Look } from "tisty-api";
import { adopt } from "./locales";

// Tisty's own colours on this frame's root, under the names its own pages read them by.
export function wear(look: Look, root: HTMLElement = document.documentElement) {
  const colours = {
    ...look.theme,
    ...Object.fromEntries(
      Object.entries(look.hues ?? {}).map(([hue, said]) => [`hue-${hue}`, said]),
    ),
    urgent: look.urgent,
    lift: look.lift,
  };
  for (const [name, said] of Object.entries(colours)) {
    if (said) root.style.setProperty(`--tisty-${name}`, said);
  }
  root.dataset.theme = look.dark ? "dark" : "light";
  root.style.colorScheme = look.dark ? "dark" : "light";
  adopt(look.language);
}
