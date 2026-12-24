import type { Look } from "tisty-api";
import { adopt } from "./locales";

export function wear(look: Look, root: HTMLElement = document.documentElement) {
  const said: readonly (readonly [string, string])[] = [
    ...Object.entries({ ...look.theme }),
    ...Object.entries({ ...look.hues }).map(([hue, one]) => [`hue-${hue}`, one] as const),
    ["urgent", look.urgent],
    ["lift", look.lift],
  ];
  for (const [name, one] of said) if (one) root.style.setProperty(`--tisty-${name}`, one);
  root.dataset.theme = look.dark ? "dark" : "light";
  root.style.colorScheme = look.dark ? "dark" : "light";
  adopt(look.language);
}
