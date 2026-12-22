import type { HueToken, Look, ThemeToken } from "tisty-api";
import { locale, onTongue } from "../locales";

export const THEME_TOKENS: readonly ThemeToken[] = [
  "bg",
  "panel",
  "rail",
  "desk",
  "sheet",
  "ink",
  "soft",
  "faint",
  "accent",
  "line",
  "hair",
  "hover",
  "active",
  "accent-soft",
];

export const HUE_TOKENS: readonly HueToken[] = [
  "red",
  "orange",
  "amber",
  "green",
  "teal",
  "blue",
  "indigo",
  "purple",
  "pink",
  "brown",
  "gray",
  "coral",
];

export const LOOK_METHOD = "look";
export const LOOK_TIMEOUT_MS = 2_000;

export function lookNow(root: HTMLElement = document.documentElement): Look {
  const style = (root.ownerDocument.defaultView ?? window).getComputedStyle(root);
  const read = (name: string) => style.getPropertyValue(`--tisty-${name}`).trim();
  const theme = Object.fromEntries(THEME_TOKENS.map((token) => [token, read(token)])) as Record<
    ThemeToken,
    string
  >;
  const hues = Object.fromEntries(HUE_TOKENS.map((hue) => [hue, read(`hue-${hue}`)])) as Record<
    HueToken,
    string
  >;
  const dark = root.dataset.theme === "dark" || root.classList.contains("dark");
  // The page's words, where the frame sits in one: its design says how large they are.
  const words = root.querySelector(".page") ?? root;
  const size = Number.parseFloat(
    (root.ownerDocument.defaultView ?? window).getComputedStyle(words).fontSize,
  );
  return {
    theme,
    hues,
    urgent: read("urgent"),
    lift: read("lift"),
    dark,
    language: locale(),
    ...(size > 0 ? { size } : {}),
  };
}

// A theme reaches the window as an attribute on the root or a style in the head, so both are watched.
export function onLook(
  hear: (look: Look) => void,
  root: HTMLElement = document.documentElement,
): () => void {
  let last = JSON.stringify(lookNow(root));
  const changed = () => {
    const now = lookNow(root);
    const said = JSON.stringify(now);
    if (said === last) return;
    last = said;
    hear(now);
  };
  const View = root.ownerDocument.defaultView?.MutationObserver ?? MutationObserver;
  const watching = new View(changed);
  watching.observe(root, {
    attributes: true,
    attributeFilter: ["data-theme", "data-plugin-theme", "style", "class", "lang"],
  });
  const head = root.ownerDocument.head;
  if (head) watching.observe(head, { childList: true, subtree: true, characterData: true });
  const leave = onTongue(changed);
  return () => {
    watching.disconnect();
    leave();
  };
}
