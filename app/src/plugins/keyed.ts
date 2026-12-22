import type { PageKind } from "tisty-api";
import { modKey } from "../ui/macKeys";

export const KEYS_SAID = "tisty-keys";
export const ACTED = "acted";
export const MENU = "menu";
const SEALED_ORIGIN = "null";

interface Shortcut {
  readonly name: string;
  readonly key: string;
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
  letter("seek", "f", { only: "block" }),
];

const ctrlCommands = modKey({ ctrlKey: true, metaKey: false });

const heardIn = (kind: PageKind, whole: boolean) =>
  SHORTCUTS.filter(({ only }) => (only ? only === kind : whole));

export const told = (kind: PageKind = "view", whole = true) =>
  heardIn(kind, whole).map(({ name, key, code, shift, command, keeps }) => ({
    name,
    lower: key.length === 1 ? key.toLowerCase() : key,
    upper: key.toUpperCase(),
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
  // The press fell in the frame, so the engine left the words chosen elsewhere, whose menu this is not.
  const chosen = frame.ownerDocument.getSelection();
  if (chosen && !chosen.isCollapsed && !chosen.getRangeAt(0).intersectsNode(frame))
    chosen.collapseToEnd();
  frame.dispatchEvent(new MouseEvent("contextmenu", pressed));
};

let answering = false;

export const answersKeys = (yes: boolean) => {
  answering = yes;
};

export function hearsKeys(
  frame: HTMLIFrameElement,
  kind: PageKind = "view",
  onActed?: () => void,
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
      if (data === ACTED) return onActed?.();
      if (Array.isArray(data) && data[0] === MENU)
        return menus ? asksMenu(frame, data[1], data[2]) : undefined;
      const one = heard.find(({ name }) => name === data);
      if (one && page.activeElement === frame && page.hasFocus())
        document.body.dispatchEvent(pressed(one));
    };
    if (menus) port.postMessage(MENU);
    if (heard.length) port.postMessage(told(kind, answering));
  };
  window?.addEventListener("message", met);
  return () => {
    window?.removeEventListener("message", met);
    port?.close();
  };
}
