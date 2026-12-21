import { modKey } from "../ui/macKeys";

export const KEYS_SAID = "tisty-keys";

interface Shortcut {
  readonly name: string;
  readonly key: string;
  readonly code: string;
  // Null where the layout decides: on a Spanish one `/` is Shift+7.
  readonly shift: boolean | null;
  readonly command: boolean;
  // Where the person writes and the key belongs to the words, as in the window's own pages.
  readonly keeps: "nowhere" | "rich" | "fields";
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

// The only keys that leave a plugin's frame, each a shortcut of Tisty's own that works from anywhere in the window.
export const SHORTCUTS: readonly Shortcut[] = [
  letter("palette", "p"),
  letter("actions", "p", { shift: true }),
  letter("find", "k", { keeps: "rich" }),
  letter("newDoc", "n"),
  letter("fold", "b", { keeps: "fields" }),
  letter("shortcuts", "/", { code: "Slash", shift: null, keeps: "fields" }),
  letter("help", "F1", { code: "F1", shift: null, command: false }),
];

const ctrlCommands = modKey({ ctrlKey: true, metaKey: false });

// What the frame needs to know them by, and no more.
export const told = () =>
  SHORTCUTS.map(({ name, key, code, shift, command, keeps }) => ({
    name,
    lower: key.length === 1 ? key.toLowerCase() : key,
    upper: key.toUpperCase(),
    code,
    // On a keyboard that writes no Latin the letter printed on the key counts, never a sign's place.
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

// Tisty's script runs first in every plugin's frame and sends a port of its own before the plugin says anything, so the
// first message is the one that counts: a plugin has no port to press a shortcut with. The key is made here, from the
// list above, so nothing else the frame could say reaches the window.
export function hearsKeys(frame: HTMLIFrameElement): () => void {
  const page = frame.ownerDocument;
  const window = page.defaultView;
  let port: MessagePort | undefined;
  const met = (event: MessageEvent) => {
    if (!event.source || event.source !== frame.contentWindow) return;
    window?.removeEventListener("message", met);
    if (event.data !== KEYS_SAID || !event.ports[0]) return;
    port = event.ports[0];
    port.onmessage = ({ data }) => {
      const one = SHORTCUTS.find(({ name }) => name === data);
      // Nor does a frame the person is not in: one out of sight never holds the focus.
      if (one && page.activeElement === frame && page.hasFocus())
        document.body.dispatchEvent(pressed(one));
    };
    port.postMessage(told());
  };
  window?.addEventListener("message", met);
  return () => {
    window?.removeEventListener("message", met);
    port?.close();
  };
}
