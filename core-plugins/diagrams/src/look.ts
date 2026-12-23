import type { Look } from "tisty-api";
import { adopt } from "./own";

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
  for (const [name, said] of Object.entries(colours))
    if (said) root.style.setProperty(`--tisty-${name}`, said);
  if (look.size) root.style.setProperty("--words", `${look.size}px`);
  root.dataset.theme = look.dark ? "dark" : "light";
  // A frame of another scheme than its page is given an opaque white ground.
  root.style.colorScheme = look.dark ? "dark" : "light";
  adopt(look.language);
}
