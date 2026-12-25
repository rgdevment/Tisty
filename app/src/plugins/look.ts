import type { Hues, Look, ThemeToken } from "tisty-api";
import { locale, onTongue } from "../locales";

type HueToken = keyof Hues;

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

export const LOOK_METHOD = "look.changed";
export const LOOK_TIMEOUT_MS = 2_000;

const isDark = (root: HTMLElement) =>
  root.dataset.theme === "dark" || root.classList.contains("dark");

export function lookNow(root: HTMLElement = document.documentElement): Look {
  const around = document.documentElement;
  const dark = isDark(root);
  const styles = [(root.ownerDocument.defaultView ?? window).getComputedStyle(root)];
  // A sheet names only the colours it wears: the rest are the window's, unless one is light and the other dark.
  if (root !== around && isDark(around) === dark) styles.push(getComputedStyle(around));
  const worn = (name: string) =>
    styles.map((one) => one.getPropertyValue(name).trim()).find(Boolean) ?? "";
  const read = (name: string) => worn(`--tisty-${name}`);
  const theme = Object.fromEntries(THEME_TOKENS.map((token) => [token, read(token)])) as Record<
    ThemeToken,
    string
  >;
  const hues = Object.fromEntries(HUE_TOKENS.map((hue) => [hue, read(`hue-${hue}`)])) as Record<
    HueToken,
    string
  >;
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
    // A sheet that wears no look of the window gets what Classic draws, in colours of its own.
    shade: worn("--look-shade") || (theme.hair && `0 0 0 1px ${theme.hair}`),
    block: worn("--look-block") || theme.panel,
    onAccent: theme.bg,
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
  // A sheet wears the window's colours where it names none, so the window is watched with it.
  const watching = [...new Set([root, document.documentElement])].map((one) => {
    const View = one.ownerDocument.defaultView?.MutationObserver ?? MutationObserver;
    const each = new View(changed);
    each.observe(one, {
      attributes: true,
      attributeFilter: [
        "data-theme",
        "data-plugin-theme",
        "data-look",
        "data-tone",
        "style",
        "class",
        "lang",
      ],
    });
    const { head } = one.ownerDocument;
    if (head) each.observe(head, { childList: true, subtree: true, characterData: true });
    return each;
  });
  const leave = onTongue(changed);
  return () => {
    for (const each of watching) each.disconnect();
    leave();
  };
}
