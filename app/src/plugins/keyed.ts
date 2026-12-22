import type { PageKind } from "tisty-api";
import { modKey } from "../ui/macKeys";

export const KEYS_SAID = "tisty-keys";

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

let answering = false;

export const answersKeys = (yes: boolean) => {
  answering = yes;
};

export function hearsKeys(frame: HTMLIFrameElement, kind: PageKind = "view"): () => void {
  const page = frame.ownerDocument;
  const window = page.defaultView;
  let port: MessagePort | undefined;
  const met = (event: MessageEvent) => {
    if (!event.source || event.source !== frame.contentWindow) return;
    window?.removeEventListener("message", met);
    const heard = heardIn(kind, answering);
    if (event.data !== KEYS_SAID || !event.ports[0] || !heard.length) return;
    port = event.ports[0];
    port.onmessage = ({ data }) => {
      const one = heard.find(({ name }) => name === data);
      if (one && page.activeElement === frame && page.hasFocus())
        document.body.dispatchEvent(pressed(one));
    };
    port.postMessage(told(kind, answering));
  };
  window?.addEventListener("message", met);
  return () => {
    window?.removeEventListener("message", met);
    port?.close();
  };
}
