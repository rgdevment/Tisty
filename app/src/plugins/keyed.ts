import type { PageKind } from "tisty-api";
import { modKey } from "../ui/macKeys";

export const KEYS_SAID = "tisty-keys";
export const ACTED = "acted";
export const MENU = "menu";
export const STEPPED = "stepped";
export const MOVED = "moved";
export const PRESSED = "pressed";
export const TURNED = "turned";
export const OVER = "over";
export const AWAY = "away";
export const ESCAPED = "escape";
const POINTED = "tisty:frame-pointed";
const ESCAPES = "tisty:frame-escapes";
const SEALED_ORIGIN = "null";

interface Shortcut {
  readonly name: string;
  readonly key: string;
  /** Another that asks for the same, as the one a layout writes with Shift. */
  readonly alike?: string;
  readonly code: string;
  readonly shift: boolean | null;
  readonly command: boolean;
  readonly keeps: "nowhere" | "rich" | "fields";
  readonly only?: PageKind;
}

const letter = (name: string, key: string, more: Partial<Shortcut> = {}): Shortcut => ({
  name,
  key,
  code: `Key${key.toUpperCase()}`,
  shift: false,
  command: true,
  keeps: "nowhere",
  ...more,
});

export const SHORTCUTS: readonly Shortcut[] = [
  letter("palette", "p"),
  letter("actions", "p", { shift: true }),
  letter("find", "k", { keeps: "rich" }),
  letter("newDoc", "n"),
  letter("fold", "b", { keeps: "fields" }),
  letter("shortcuts", "/", { code: "Slash", shift: null, keeps: "fields" }),
  letter("help", "F1", { code: "F1", shift: null, command: false }),
  letter("bigger", "+", { alike: "=", code: "NumpadAdd", shift: null }),
  letter("smaller", "-", { alike: "_", code: "NumpadSubtract", shift: null }),
  letter("even", "0", { code: "Numpad0", shift: null }),
  letter("seek", "f", { only: "block" }),
  letter("reader", "r", { shift: true, only: "sheet" }),
];

const ctrlCommands = modKey({ ctrlKey: true, metaKey: false });

const heardIn = (kind: PageKind, whole: boolean) =>
  SHORTCUTS.filter(({ only }) => (only ? only === kind : whole));

export const told = (kind: PageKind = "view", whole = true) =>
  heardIn(kind, whole).map(({ name, key, alike, code, shift, command, keeps }) => ({
    name,
    lower: key.length === 1 ? key.toLowerCase() : key,
    upper: alike ?? key.toUpperCase(),
    code,
    printed: code.startsWith("Key"),
    shift,
    command: command ? (ctrlCommands ? "ctrl" : "meta") : "none",
    keeps,
  }));

const pressed = ({ key, code, shift, command }: Shortcut) =>
  new KeyboardEvent("keydown", {
    key: shift && key.length === 1 ? key.toUpperCase() : key,
    code,
    shiftKey: shift === true,
    ctrlKey: command && ctrlCommands,
    metaKey: command && !ctrlCommands,
    bubbles: true,
    cancelable: true,
  });

const share = (said: unknown) => (typeof said === "number" && said > 0 ? Math.min(said, 1) : 0);

// The page meets it on the frame as on a drawing of Tisty's own, so it opens the menu it always opens there.
const asksMenu = (frame: HTMLIFrameElement, across: unknown, down: unknown) => {
  const box = frame.getBoundingClientRect();
  const pressed = {
    bubbles: true,
    cancelable: true,
    button: 2,
    clientX: box.left + share(across) * box.width,
    clientY: box.top + share(down) * box.height,
  };
  for (const name of ["mousedown", "mouseup"]) frame.dispatchEvent(new MouseEvent(name, pressed));
  frame.dispatchEvent(new MouseEvent("contextmenu", pressed));
};

/** Tells a block's page whether the mouse rests on it, which the page cannot know until it moves. */
export const pointsAt = (frame: HTMLIFrameElement, over: boolean) =>
  frame.dispatchEvent(new CustomEvent(POINTED, { detail: over }));

/** Hands an Escape pressed outside a view to its page, which lets go of what it holds before it is left. False with no page to take it. */
export const escapesIn = (frame: HTMLIFrameElement): boolean =>
  !frame.dispatchEvent(new CustomEvent(ESCAPES, { cancelable: true }));

let answering = false;

export const answersKeys = (yes: boolean) => {
  answering = yes;
};

export interface Heard {
  /** A press of the person's, and whether it only walks to the next button. */
  onActed?(walking?: boolean): void;
  /** They scrolled something in the frame. */
  onMoved?(): void;
  /** They pressed inside the frame, with no word yet on what the press did. */
  onPressed?(): void;
  /** The keys came to the frame, or left it. */
  onTurned?(): void;
}

export function hearsKeys(
  frame: HTMLIFrameElement,
  kind: PageKind = "view",
  { onActed, onMoved, onPressed, onTurned }: Heard = {},
): () => void {
  const page = frame.ownerDocument;
  const window = page.defaultView;
  let port: MessagePort | undefined;
  const met = (event: MessageEvent) => {
    if (!event.source || event.source !== frame.contentWindow) return;
    window?.removeEventListener("message", met);
    if (event.origin !== SEALED_ORIGIN) return;
    if (event.data !== KEYS_SAID || !event.ports[0]) return;
    port = event.ports[0];
    const heard = heardIn(kind, answering);
    const menus = kind === "block";
    port.onmessage = ({ data }) => {
      if (data === ACTED || data === STEPPED) return onActed?.(data === STEPPED);
      if (data === MOVED) return onMoved?.();
      if (data === PRESSED) return onPressed?.();
      if (data === TURNED) return onTurned?.();
      if (Array.isArray(data) && data[0] === MENU)
        return menus ? asksMenu(frame, data[1], data[2]) : undefined;
      const one = heard.find(({ name }) => name === data);
      if (one && page.activeElement === frame && page.hasFocus())
        document.body.dispatchEvent(pressed(one));
    };
    if (menus) port.postMessage(MENU);
    if (heard.length) port.postMessage(told(kind, answering));
  };
  const points = (event: Event) =>
    port?.postMessage((event as CustomEvent<boolean>).detail ? OVER : AWAY);
  const escapes = (event: Event) => {
    if (!port) return;
    port.postMessage(ESCAPED);
    event.preventDefault();
  };
  window?.addEventListener("message", met);
  frame.addEventListener(ESCAPES, escapes);
  if (kind === "block") frame.addEventListener(POINTED, points);
  return () => {
    frame.removeEventListener(POINTED, points);
    frame.removeEventListener(ESCAPES, escapes);
    window?.removeEventListener("message", met);
    port?.close();
  };
}
