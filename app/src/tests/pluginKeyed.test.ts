import { readFileSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  ACTED,
  answersKeys,
  escapesIn,
  hearsKeys,
  KEYS_SAID,
  MENU,
  MOVED,
  PRESSED,
  pointsAt,
  SHORTCUTS,
  STEPPED,
  TURNED,
  told,
} from "../plugins/keyed";
import { quickly } from "../ui/quickly";
import { readerAsked } from "../ui/ReaderMode";
import { findAsked, textSizeAsked } from "../ui/wholeKeys";
import { inTheRepo } from "./repo";

const WINDOW = "http://tauri.localhost";
const SCRIPT = readFileSync(inTheRepo("app/src-tauri/src/plugin_keys.js"), "utf8").replace(
  "{{window}}",
  WINDOW,
);

type Win = Window & typeof globalThis;

const TRUSTED = "event.isTrusted";
const pressedOnes = new WeakSet<Event>();

const press = (win: Win, on: Element, init: KeyboardEventInit) => {
  const event = new win.KeyboardEvent("keydown", {
    bubbles: true,
    cancelable: true,
    composed: true,
    ...init,
  });
  pressedOnes.add(event);
  on.dispatchEvent(event);
  pressedOnes.delete(event);
  return event;
};

const pointed = (win: Win, on: Element, name = "pointerup", init: MouseEventInit = {}) => {
  const event = new win.MouseEvent(name, {
    bubbles: true,
    cancelable: true,
    composed: true,
    ...init,
  });
  pressedOnes.add(event);
  on.dispatchEvent(event);
  pressedOnes.delete(event);
  return event;
};

const runs = (self: object, script = SCRIPT.replace(TRUSTED, "self.trusts(event)")) =>
  new Function("self", script)(self);

interface Port {
  onmessage: ((event: { data: unknown }) => void) | null;
  readonly said: unknown[];
}

const framed = (origin = "null", protocol = "http:") => {
  const frame = document.createElement("iframe");
  document.body.append(frame);
  const win = frame.contentWindow as unknown as Win;
  Object.defineProperty(win.HTMLElement.prototype, "isContentEditable", {
    configurable: true,
    get(this: Element) {
      return this.hasAttribute("contenteditable");
    },
  });
  const said: unknown[] = [];
  const port1 = { onmessage: null, said } as unknown as Port;
  const parent = { postMessage: vi.fn() };
  const woken = { at: 60_000, active: false };
  class Activation {
    get isActive() {
      return woken.active;
    }
  }
  const self = {
    origin,
    location: { protocol },
    parent,
    KeyboardEvent: win.KeyboardEvent,
    MessageEvent: win.MessageEvent,
    MouseEvent: win.MouseEvent,
    get innerWidth() {
      return 200;
    },
    get innerHeight() {
      return 100;
    },
    HTMLElement: win.HTMLElement,
    Element: win.Element,
    Event: win.Event,
    EventTarget: win.EventTarget,
    MessagePort: {
      prototype: {
        postMessage(this: Port, one: unknown) {
          this.said.push(one);
        },
      },
    },
    MessageChannel: function made() {
      return { port1, port2: "port2" };
    },
    document: win.document,
    addEventListener: win.addEventListener.bind(win),
    trusts: (event: Event) => pressedOnes.has(event),
    performance: { now: () => woken.at },
    navigator: { userActivation: new Activation() },
  };
  runs(self);
  const tell = (list: unknown) =>
    port1.onmessage?.(new win.MessageEvent("message", { data: list }) as never);
  return { frame, win, body: win.document.body, said, parent, self, tell, woken };
};

const CTRL = { ctrlKey: true };

afterEach(() => {
  document.body.replaceChildren();
  vi.restoreAllMocks();
});

describe("the keys in a plugin's frame", () => {
  let one: ReturnType<typeof framed>;
  beforeEach(() => {
    one = framed();
    one.tell(told());
  });

  it("asks the engine itself, once, whether the person acted", () => {
    expect(SCRIPT.split(TRUSTED)).toHaveLength(2);
    const heard = vi.fn();
    runs({ ...one.self, addEventListener: heard }, SCRIPT);
    const [kind, hears, first] = heard.mock.calls[0];
    expect([kind, first]).toEqual(["keydown", true]);
    const made = new one.win.KeyboardEvent("keydown", { key: "n", code: "KeyN", ...CTRL });
    hears(made);
    const others = heard.mock.calls.slice(1);
    expect(others.map(([name, , before]) => [name, before])).toEqual([
      ["pointerdown", true],
      ["pointerup", true],
      ["click", true],
      ["focus", undefined],
      ["blur", undefined],
      ["contextmenu", true],
      ["pointermove", true],
      ["scroll", true],
      ["contextmenu", undefined],
    ]);
    for (const [name, met] of others) met(new one.win.Event(name));
    expect(one.said).toEqual([]);
  });

  it("sends its own port to the window and to no other page, before anything else can speak", () => {
    expect(one.parent.postMessage).toHaveBeenCalledExactlyOnceWith(KEYS_SAID, WINDOW, ["port2"]);
  });

  it("takes its turn to speak even when the rest of it cannot run, so the plugin never does", () => {
    const { self } = framed();
    const parent = { postMessage: vi.fn() };
    const addEventListener = vi.fn();
    const broken = { ...self, parent, addEventListener, KeyboardEvent: function none() {} };
    expect(() => runs(broken)).toThrow();
    expect(parent.postMessage).toHaveBeenCalledExactlyOnceWith(KEYS_SAID, WINDOW, ["port2"]);
    expect(addEventListener).not.toHaveBeenCalled();
  });

  it("stays out of the app's own pages and of a frame that has no address", () => {
    expect(framed(WINDOW).parent.postMessage).not.toHaveBeenCalled();
    expect(framed("null", "about:").parent.postMessage).not.toHaveBeenCalled();
  });

  it.each([
    ["palette", { key: "p", code: "KeyP", ...CTRL }],
    ["actions", { key: "P", code: "KeyP", shiftKey: true, ...CTRL }],
    ["find", { key: "k", code: "KeyK", ...CTRL }],
    ["newDoc", { key: "n", code: "KeyN", ...CTRL }],
    ["fold", { key: "b", code: "KeyB", ...CTRL }],
    ["shortcuts", { key: "/", code: "Digit7", shiftKey: true, ...CTRL }],
    ["help", { key: "F1", code: "F1" }],
    ["palette", { key: "з", code: "KeyP", ...CTRL }],
    ["help", { key: "F1", code: "F1", shiftKey: true }],
  ])("tells the window of %s, and the plugin never hears it", (name, init) => {
    const heard = vi.fn();
    one.win.addEventListener("keydown", heard, true);
    const event = press(one.win, one.body, init);
    expect(one.said).toEqual([name]);
    expect(event.defaultPrevented).toBe(true);
    expect(heard).not.toHaveBeenCalled();
  });

  it.each([
    ["a letter alone", { key: "p", code: "KeyP" }],
    ["another command", { key: "s", code: "KeyS", ...CTRL }],
    ["a new document with Shift", { key: "N", code: "KeyN", shiftKey: true, ...CTRL }],
    ["AltGr", { key: "k", code: "KeyK", altKey: true, ...CTRL }],
    ["a word being composed", { key: "k", code: "KeyK", isComposing: true, ...CTRL }],
    ["a button pressed with Enter", { key: "Enter", code: "Enter" }],
    ["a letter where others print a sign", { key: "ظ", code: "Slash", ...CTRL }],
    ["F1 with Ctrl", { key: "F1", code: "F1", ...CTRL }],
    ["a letter of another key in Latin", { key: "ş", code: "KeyP", ...CTRL }],
  ])("leaves %s to the plugin and tells only that the person acted", (_, init) => {
    const heard = vi.fn();
    one.win.addEventListener("keydown", heard);
    const event = press(one.win, one.body, init);
    expect(one.said).toEqual([ACTED]);
    expect(event.defaultPrevented).toBe(false);
    expect(heard).toHaveBeenCalledOnce();
  });

  it("tells the window of the page's search only where the window asked for it", () => {
    const init = { key: "f", code: "KeyF", ...CTRL };
    expect(press(one.win, one.body, init).defaultPrevented).toBe(false);
    expect(one.said).toEqual([ACTED]);
    const block = framed();
    block.tell(told("block"));
    expect(press(block.win, block.body, init).defaultPrevented).toBe(true);
    expect(block.said).toEqual(["seek"]);
  });

  it("leaves every key to the plugin until the window tells which ones are its own", () => {
    const untold = framed();
    const event = press(untold.win, untold.body, { key: "k", code: "KeyK", ...CTRL });
    expect(untold.said).toEqual([ACTED]);
    expect(event.defaultPrevented).toBe(false);
  });

  it("tells a key held down once, and keeps the engine from acting on the rest", () => {
    const init = { key: "n", code: "KeyN", ...CTRL };
    press(one.win, one.body, init);
    const again = press(one.win, one.body, { ...init, repeat: true });
    expect(one.said).toEqual(["newDoc"]);
    expect(again.defaultPrevented).toBe(true);
  });

  it("leaves the words being written their own keys", () => {
    const field = one.win.document.createElement("textarea");
    const rich = one.win.document.createElement("div");
    rich.setAttribute("contenteditable", "true");
    one.body.append(field, rich);
    press(one.win, field, { key: "b", code: "KeyB", ...CTRL });
    press(one.win, field, { key: "/", code: "Slash", ...CTRL });
    press(one.win, rich, { key: "b", code: "KeyB", ...CTRL });
    press(one.win, rich, { key: "k", code: "KeyK", ...CTRL });
    expect(one.said).toEqual([ACTED, ACTED, ACTED, ACTED]);
    one.said.length = 0;
    press(one.win, field, { key: "k", code: "KeyK", ...CTRL });
    press(one.win, rich, { key: "p", code: "KeyP", ...CTRL });
    expect(one.said).toEqual(["find", "palette"]);
  });

  it("is not fooled by a key the plugin makes, nor by one it kept", () => {
    const init = { key: "n", code: "KeyN", ...CTRL };
    one.body.dispatchEvent(new one.win.KeyboardEvent("keydown", { ...init, bubbles: true }));
    expect(one.said).toEqual([]);
    const kept = press(one.win, one.body, { key: "x", code: "KeyX" });
    one.body.dispatchEvent(kept);
    expect(one.said).toEqual([ACTED]);
  });

  it("tells each click once, before the plugin hears it, whatever the plugin does with it", () => {
    const order: string[] = [];
    one.win.addEventListener(
      "pointerup",
      (event) => {
        order.push(`plugin after ${one.said.length}`);
        event.stopImmediatePropagation();
      },
      true,
    );
    pointed(one.win, one.body);
    pointed(one.win, one.body);
    expect(order).toEqual(["plugin after 1", "plugin after 2"]);
    expect(one.said).toEqual([ACTED, ACTED]);
  });

  it("tells nothing of a gesture the plugin makes up, in any way it has", () => {
    const { win, body } = one;
    const button = win.document.createElement("button");
    body.append(button);
    button.click();
    const forged = (name: string) => new win.Event(name, { bubbles: true, composed: true });
    for (const name of ["pointerdown", "pointerup", "mousedown", "mouseup", "click", "touchend"])
      button.dispatchEvent(forged(name));
    button.dispatchEvent(
      new win.KeyboardEvent("keydown", { key: "Enter", code: "Enter", bubbles: true }),
    );
    expect(one.said).toEqual([]);
    const real = pointed(win, button);
    button.dispatchEvent(real);
    expect(one.said).toEqual([ACTED]);
  });

  it("tells Tab as a step, and any other key as a press", () => {
    press(one.win, one.body, { key: "Tab", code: "Tab" });
    press(one.win, one.body, { key: "Tab", code: "Tab", shiftKey: true });
    press(one.win, one.body, { key: "Enter", code: "Enter" });
    press(one.win, one.body, { key: "Tab", code: "Tab", repeat: true });
    expect(one.said).toEqual([STEPPED, STEPPED, ACTED]);
  });

  it("tells once that the person scrolled something in it, and nothing of a made-up scroll", () => {
    const { win, body } = one;
    const list = win.document.createElement("div");
    body.append(list);
    list.dispatchEvent(new win.Event("scroll"));
    expect(one.said).toEqual([]);
    pointed(win, list, "scroll");
    pointed(win, list, "scroll");
    pointed(win, body, "scroll");
    expect(one.said).toEqual([MOVED]);
  });

  it("tells a button pressed by a screen reader, with no key nor pointer", () => {
    const { win, body, woken } = one;
    pointed(win, body, "click");
    expect(one.said).toEqual([]);
    woken.active = true;
    pointed(win, body, "click");
    expect(one.said).toEqual([PRESSED, ACTED]);
  });

  it("says a press of the pointer as it goes down, and nothing of one the plugin makes up", () => {
    const { win, body } = one;
    body.dispatchEvent(new win.Event("pointerdown", { bubbles: true, composed: true }));
    expect(one.said).toEqual([]);
    pointed(win, body, "pointerdown");
    expect(one.said).toEqual([PRESSED]);
  });

  it("says that the keys came to it and left it, and nothing of a focus the plugin makes up", () => {
    const { win } = one;
    win.dispatchEvent(new win.Event("focus"));
    win.dispatchEvent(new win.Event("blur"));
    expect(one.said).toEqual([]);
    pointed(win, win as unknown as Element, "focus");
    pointed(win, win as unknown as Element, "blur");
    expect(one.said).toEqual([TURNED, TURNED]);
  });

  it("never says a key was a press of the pointer", () => {
    press(one.win, one.body, { key: "x", code: "KeyX" });
    press(one.win, one.body, { key: "Enter", code: "Enter" });
    press(one.win, one.body, { key: "Tab", code: "Tab" });
    expect(one.said).toEqual([ACTED, ACTED, STEPPED]);
  });

  it("takes no click a plugin brings about through a label while a gesture still wakes the frame", () => {
    const { win, body, woken } = one;
    const wakes = [
      () => pointed(win, body),
      () => pointed(win, body, "pointerdown"),
      () => press(win, body, { key: "x", code: "KeyX", repeat: true }),
      () => press(win, body, { key: "k", code: "KeyK", ...CTRL }),
      () => {
        woken.at += 10_000;
        pointed(win, body, "click");
      },
    ];
    for (const wake of wakes) {
      woken.active = true;
      wake();
      one.said.length = 0;
      for (const later of [0, 1_000, 4_000]) {
        woken.at += later;
        pointed(win, body, "click");
      }
      expect(one.said, String(wake)).toEqual([]);
      woken.active = false;
      woken.at += 1;
      pointed(win, body, "click");
      expect(one.said, String(wake)).toEqual([]);
    }
  });

  it("keeps the shortcuts where the engine tells no activation", () => {
    const { self, win, body, said, tell } = framed();
    said.length = 0;
    expect(() => runs({ ...self, navigator: {} })).not.toThrow();
    tell(told());
    press(win, body, { key: "k", code: "KeyK", ...CTRL });
    expect(said).toContain("find");
  });

  it("shows the browser's menu only where the person writes, as in the window", () => {
    const { win, body, said } = one;
    const menuOn = (tag: string, attribute?: string) => {
      const at = win.document.createElement(tag);
      if (attribute) at.setAttribute(attribute, "true");
      body.append(at);
      return !pointed(win, at, "contextmenu").defaultPrevented;
    };
    expect(["input", "textarea"].map((tag) => menuOn(tag))).toEqual([true, true]);
    expect(menuOn("div", "contenteditable")).toBe(true);
    expect(["p", "img", "a", "button", "select"].map((tag) => menuOn(tag))).toEqual(
      Array(5).fill(false),
    );
    expect(said).toEqual([]);
  });

  it("leaves a plugin its own menu, whose event reaches it untouched", () => {
    const { win, body } = one;
    const met: boolean[] = [];
    body.addEventListener("contextmenu", (event) => met.push(event.defaultPrevented));
    expect(pointed(win, body, "contextmenu").defaultPrevented).toBe(true);
    expect(met).toEqual([false]);
  });

  it("hears an Escape the window hands it as the page hears its own, and tells it as no press", () => {
    const { win, tell, said } = one;
    const met: string[] = [];
    win.addEventListener("keydown", (event) => met.push(event.key));

    tell("escape");

    expect(met).toEqual(["Escape"]);
    expect(said).toEqual([]);
  });

  it("says the mouse rests on it until the mouse moves there, or leaves", () => {
    const { win, body, tell, said } = one;
    const says = () => win.document.documentElement.hasAttribute("data-pointed");
    tell("over");
    expect(says()).toBe(true);
    body.dispatchEvent(new win.MouseEvent("pointermove", { bubbles: true }));
    expect(says()).toBe(true);
    pointed(win, body, "pointermove");
    expect(says()).toBe(false);

    tell("over");
    tell("away");
    expect(says()).toBe(false);
    expect(said).toEqual([]);
  });

  it("tells over a block where the menu was asked, before the plugin can hear of it", () => {
    const { win, body, said, tell } = one;
    const heard = vi.fn();
    win.addEventListener("contextmenu", heard, true);
    body.addEventListener("contextmenu", heard);
    tell(MENU);

    const asked = pointed(win, body, "contextmenu", { clientX: 50, clientY: 75 });
    body.dispatchEvent(new win.MouseEvent("contextmenu", { bubbles: true, cancelable: true }));

    expect(said).toEqual([[MENU, 0.25, 0.75]]);
    expect(asked.defaultPrevented).toBe(true);
    expect(heard.mock.calls.map(([event]) => event === asked)).toEqual([false, false]);
    press(win, body, { key: "k", code: "KeyK", ...CTRL });
    expect(said).toContain("find");
  });

  it("tells it whatever the plugin makes of the parts of its own window", () => {
    const { win, body, said, self, tell } = one;
    tell(MENU);
    for (const name of ["innerWidth", "innerHeight"])
      Object.defineProperty(self, name, {
        configurable: true,
        get: () => {
          throw new Error("hidden");
        },
      });
    pointed(win, body, "contextmenu", { clientX: 50, clientY: 75 });
    expect(said).toEqual([[MENU, 0.25, 0.75]]);
  });

  it("tells it with no place where the engine keeps the size to itself", () => {
    const { self, win, body, said, tell } = framed();
    said.length = 0;
    runs(
      Object.defineProperties({ ...self }, { innerWidth: { value: 9 }, innerHeight: { value: 9 } }),
    );
    tell(MENU);
    pointed(win, body, "contextmenu", { clientX: 50, clientY: 75 });
    expect(said).toContainEqual([MENU, 0, 0]);
  });

  it("leaves over a block the menu of a field, where the person writes", () => {
    const { win, body, said, tell } = one;
    const field = win.document.createElement("textarea");
    body.append(field);
    tell(MENU);
    expect(pointed(win, field, "contextmenu").defaultPrevented).toBe(false);
    expect(said).toEqual([]);
  });

  it("never counts asking for that menu as a press the plugin may use", () => {
    const { win, body, said, tell } = one;
    const click = (init: MouseEventInit, order: readonly string[]) => {
      for (const name of order) pointed(win, body, name, init);
    };
    tell(MENU);
    click({ button: 2 }, ["pointerdown", "pointerup", "contextmenu"]);
    click({ button: 2 }, ["pointerdown", "contextmenu", "pointerup"]);
    click({ button: 0, ctrlKey: true }, ["pointerdown", "contextmenu", "pointerup"]);
    press(win, body, { key: "ContextMenu", code: "ContextMenu" });
    press(win, body, { key: "F10", code: "F10", shiftKey: true });
    expect(said).toEqual(
      Array(3)
        .fill([PRESSED, [MENU, 0, 0]])
        .flat(1),
    );

    said.length = 0;
    click({ button: 0 }, ["pointerdown", "pointerup"]);
    press(win, body, { key: "F10", code: "F10" });
    expect(said).toEqual([PRESSED, ACTED, ACTED]);
  });

  it("takes no held key, bare modifier nor Escape for a gesture", () => {
    for (const key of ["Shift", "Control", "Alt", "AltGraph", "Meta", "Escape"])
      press(one.win, one.body, { key, code: key });
    press(one.win, one.body, { key: "x", code: "KeyX", repeat: true });
    expect(one.said).toEqual([]);
  });

  it("reads the key pressed, whatever the plugin made of the page's own parts", () => {
    const { win } = one;
    const lie = (of: object, name: string, value: unknown) =>
      Object.defineProperty(of, name, { configurable: true, get: () => value });
    lie(win.KeyboardEvent.prototype, "key", "n");
    lie(win.KeyboardEvent.prototype, "code", "KeyN");
    lie(win.KeyboardEvent.prototype, "ctrlKey", true);
    press(win, one.body, { key: "x", code: "KeyX" });
    expect(one.said).toEqual([ACTED]);
    const spied = vi.fn();
    one.self.MessagePort.prototype.postMessage = spied;
    win.Event.prototype.stopImmediatePropagation = spied;
    press(win, one.body, { key: "k", code: "KeyK", ...CTRL });
    expect(one.said).toEqual([ACTED, "find"]);
    expect(spied).not.toHaveBeenCalled();
  });
});

describe("the window that hears a plugin's frame", () => {
  beforeEach(() => answersKeys(true));
  const met = (kind?: "view" | "block" | "sheet") => {
    const frame = document.createElement("iframe");
    document.body.append(frame);
    const acted = vi.fn();
    const drop = hearsKeys(frame, kind, { onActed: acted });
    const port = { postMessage: vi.fn(), close: vi.fn(), onmessage: null as Port["onmessage"] };
    const say = (
      data: unknown,
      ports: unknown[],
      source: unknown = frame.contentWindow,
      origin = "null",
    ) => {
      const event = new MessageEvent("message", { data, origin });
      Object.defineProperties(event, { source: { value: source }, ports: { value: ports } });
      window.dispatchEvent(event);
    };
    const heard = vi.fn();
    window.addEventListener("keydown", heard);
    const focused = (yes: boolean) =>
      vi.spyOn(document, "activeElement", "get").mockReturnValue(yes ? frame : document.body);
    focused(true);
    const inFront = vi.spyOn(document, "hasFocus").mockReturnValue(true);
    return {
      inFront,
      acted,
      frame,
      port,
      say,
      heard,
      focused,
      drop: () => {
        drop();
        window.removeEventListener("keydown", heard);
      },
    };
  };

  it("tells the frame its own closed list and presses each one in the window", () => {
    const { port, say, heard, drop } = met();
    say(KEYS_SAID, [port]);
    expect(port.postMessage).toHaveBeenCalledExactlyOnceWith(told());
    for (const { name } of SHORTCUTS) port.onmessage?.({ data: name });
    const keys = heard.mock.calls.map(([event]) => event as KeyboardEvent);
    expect(keys.map((one) => `${one.ctrlKey ? "^" : ""}${one.key}`)).toEqual([
      "^p",
      "^P",
      "^k",
      "^n",
      "^b",
      "^/",
      "F1",
      "^+",
      "^-",
      "^0",
    ]);
    expect(keys.slice(-3).map(textSizeAsked)).toEqual([1, -1, 0]);
    expect(keys.every((one) => one.target === document.body)).toBe(true);
    drop();
  });

  it("hands the frame an Escape once its page is there to take it, and not after", () => {
    const { port, say, frame, drop } = met();
    expect(escapesIn(frame)).toBe(false);
    say(KEYS_SAID, [port]);

    expect(escapesIn(frame)).toBe(true);
    expect(port.postMessage).toHaveBeenLastCalledWith("escape");

    drop();
    expect(escapesIn(frame)).toBe(false);
  });

  const placed = (frame: HTMLIFrameElement) =>
    vi.spyOn(frame, "getBoundingClientRect").mockReturnValue(new DOMRect(100, 200, 400, 80));

  it("opens on a block the page's own menu, where the person asked for it", () => {
    const { port, say, frame, acted, drop } = met("block");
    placed(frame);
    const menu = vi.fn();
    const at = document.createElement("article");
    at.className = "page";
    at.innerHTML = '<figure class="plugin-block drawn" data-at="4-9"></figure>';
    document.body.append(at);
    quickly(document, () => ({ onMenu: menu }));
    at.querySelector("figure")?.append(frame);
    say(KEYS_SAID, [port], frame.contentWindow);
    expect(port.postMessage).toHaveBeenCalledWith(MENU);
    port.onmessage?.({ data: [MENU, 0.25, 0.5] });

    expect(menu).toHaveBeenCalledOnce();
    expect(menu.mock.calls[0][0]).toMatchObject({
      x: 200,
      y: 240,
      block: { at: [4, 9] },
      picked: null,
      word: null,
    });
    expect(acted).not.toHaveBeenCalled();
    drop();
  });

  it("is pressed as a drawing of Tisty's is, and leaves the words chosen elsewhere as they were", () => {
    const { port, say, frame, drop } = met("block");
    const words = document.createElement("p");
    words.textContent = "chosen words";
    frame.before(words);
    say(KEYS_SAID, [port]);
    const names: string[] = [];
    for (const name of ["mousedown", "mouseup", "contextmenu"])
      frame.addEventListener(name, (event) =>
        names.push(`${name} ${(event as MouseEvent).button}`),
      );
    const chosen = document.getSelection() as Selection;
    chosen.selectAllChildren(words);

    port.onmessage?.({ data: [MENU, 0.5, 0.5] });

    expect(names).toEqual(["mousedown 2", "mouseup 2", "contextmenu 2"]);
    expect(chosen.toString()).toBe("chosen words");
    drop();
  });

  it("keeps the menu within the frame, whatever place it is told", () => {
    const { port, say, frame, drop } = met("block");
    placed(frame);
    const places: number[][] = [];
    frame.addEventListener("contextmenu", (event) => places.push([event.clientX, event.clientY]));
    say(KEYS_SAID, [port]);
    for (const [across, down] of [
      [-3, 9],
      [Number.NaN, Number.POSITIVE_INFINITY],
      ["0.5", null],
    ])
      port.onmessage?.({ data: [MENU, across, down] });
    expect(places).toEqual([
      [100, 280],
      [100, 280],
      [100, 200],
    ]);
    drop();
  });

  it("opens no menu over a view, which is no block of a page", () => {
    const { port, say, frame, drop } = met("view");
    const asked = vi.fn();
    frame.addEventListener("contextmenu", asked);
    say(KEYS_SAID, [port]);
    port.onmessage?.({ data: [MENU, 0.5, 0.5] });
    expect(asked).not.toHaveBeenCalled();
    expect(port.postMessage).not.toHaveBeenCalledWith(MENU);
    drop();
  });

  it("does nothing with a name that is not in the list, nor with a key told whole", () => {
    const { port, say, heard, drop } = met();
    say(KEYS_SAID, [port]);
    for (const data of ["quit", "", null, 7, { name: "palette" }, { key: "Delete" }, ["palette"]])
      port.onmessage?.({ data });
    expect(heard).not.toHaveBeenCalled();
    drop();
  });

  it("leaves the frame all its keys in a window with no shortcuts of Tisty's", () => {
    answersKeys(false);
    const { port, say, heard, drop } = met();
    say(KEYS_SAID, [port]);
    expect(port.postMessage).not.toHaveBeenCalled();
    answersKeys(true);
    port.onmessage?.({ data: "palette" });
    expect(heard).not.toHaveBeenCalled();
    drop();
  });

  it("hears that the person acted in any window, and only from Tisty's own port", () => {
    for (const keys of [true, false]) {
      answersKeys(keys);
      const { port, say, acted, heard, drop } = met();
      say(KEYS_SAID, [port]);
      const forged = { postMessage: vi.fn(), onmessage: null };
      say(ACTED, []);
      say(KEYS_SAID, [forged]);
      expect(forged.onmessage).toBeNull();
      expect(acted).not.toHaveBeenCalled();
      port.onmessage?.({ data: ACTED });
      expect(acted).toHaveBeenCalledOnce();
      expect(heard).not.toHaveBeenCalled();
      drop();
    }
  });

  it("hands a press, a step and a scroll each to its own hearer", () => {
    const frame = document.createElement("iframe");
    document.body.append(frame);
    const onActed = vi.fn();
    const onMoved = vi.fn();
    const onPressed = vi.fn();
    const onTurned = vi.fn();
    const drop = hearsKeys(frame, "block", { onActed, onMoved, onPressed, onTurned });
    const port = { postMessage: vi.fn(), close: vi.fn(), onmessage: null as Port["onmessage"] };
    const event = new MessageEvent("message", { data: KEYS_SAID, origin: "null" });
    Object.defineProperties(event, {
      source: { value: frame.contentWindow },
      ports: { value: [port] },
    });
    window.dispatchEvent(event);
    port.onmessage?.({ data: ACTED });
    port.onmessage?.({ data: STEPPED });
    expect(onActed.mock.calls).toEqual([[false], [true]]);
    expect(onMoved).not.toHaveBeenCalled();
    port.onmessage?.({ data: MOVED });
    expect(onMoved).toHaveBeenCalledOnce();
    expect(onActed).toHaveBeenCalledTimes(2);
    port.onmessage?.({ data: PRESSED });
    expect([onPressed.mock.calls.length, onTurned.mock.calls.length]).toEqual([1, 0]);
    port.onmessage?.({ data: TURNED });
    expect([onPressed.mock.calls.length, onTurned.mock.calls.length]).toEqual([1, 1]);
    expect(onActed).toHaveBeenCalledTimes(2);

    pointsAt(frame, true);
    pointsAt(frame, false);
    expect(port.postMessage.mock.calls.slice(-2)).toEqual([["over"], ["away"]]);
    drop();
    pointsAt(frame, true);
    expect(port.postMessage).toHaveBeenLastCalledWith("away");
  });

  const names = (port: { postMessage: ReturnType<typeof vi.fn> }) =>
    port.postMessage.mock.calls.flatMap(([list]) =>
      Array.isArray(list) ? (list as ReturnType<typeof told>).map(({ name }) => name) : [],
    );

  it("asks for the page's search from a block's frame, never from a view's", () => {
    const view = met("view");
    view.say(KEYS_SAID, [view.port]);
    expect(names(view.port)).not.toContain("seek");
    view.port.onmessage?.({ data: "seek" });
    expect(view.heard).not.toHaveBeenCalled();
    view.drop();

    const block = met("block");
    block.say(KEYS_SAID, [block.port]);
    expect(names(block.port)).toEqual([...names(view.port), "seek"]);
    block.port.onmessage?.({ data: "seek" });
    expect(block.heard).toHaveBeenCalledOnce();
    const event = block.heard.mock.calls[0][0] as KeyboardEvent;
    expect([event.key, event.code, event.ctrlKey, event.shiftKey]).toEqual([
      "f",
      "KeyF",
      true,
      false,
    ]);
    expect(findAsked(event)).toBe(true);
    block.drop();
  });

  it("asks for reading from a sheet's frame, never from a view's", () => {
    const view = met("view");
    view.say(KEYS_SAID, [view.port]);
    expect(names(view.port)).not.toContain("reader");
    view.drop();

    const sheet = met("sheet");
    sheet.say(KEYS_SAID, [sheet.port]);
    sheet.port.onmessage?.({ data: "reader" });
    expect(readerAsked(sheet.heard.mock.calls[0][0] as KeyboardEvent)).toBe(true);
    sheet.drop();
  });

  it("asks a block's frame for the search alone in a window with no shortcuts of Tisty's", () => {
    answersKeys(false);
    const { port, say, heard, drop } = met("block");
    say(KEYS_SAID, [port]);
    expect(names(port)).toEqual(["seek"]);
    port.onmessage?.({ data: "palette" });
    expect(heard).not.toHaveBeenCalled();
    port.onmessage?.({ data: "seek" });
    expect(heard).toHaveBeenCalledOnce();
    drop();
  });

  it("hears that the person acted in any window, and only from Tisty's own port", () => {
    for (const keys of [true, false]) {
      answersKeys(keys);
      const { port, say, acted, heard, drop } = met();
      say(KEYS_SAID, [port]);
      const forged = { postMessage: vi.fn(), onmessage: null };
      say(ACTED, []);
      say(KEYS_SAID, [forged]);
      expect(forged.onmessage).toBeNull();
      expect(acted).not.toHaveBeenCalled();
      port.onmessage?.({ data: ACTED });
      expect(acted).toHaveBeenCalledOnce();
      expect(heard).not.toHaveBeenCalled();
      drop();
    }
  });

  it("takes the first message of the frame and never a second", () => {
    const { port, say, drop } = met();
    say(KEYS_SAID, [port]);
    const forged = { postMessage: vi.fn(), onmessage: null };
    say(KEYS_SAID, [forged]);
    expect(forged.postMessage).not.toHaveBeenCalled();
    expect(forged.onmessage).toBeNull();
    drop();
  });

  it("hears no port at all from a frame whose first message was another", () => {
    const { port, say, drop } = met();
    say("hi", []);
    say(KEYS_SAID, [port]);
    expect(port.postMessage).not.toHaveBeenCalled();
    drop();
  });

  it("hears no port from a frame that kept an origin of its own", () => {
    for (const origin of ["http://tauri.localhost", "tauri://localhost", ""]) {
      const { frame, port, say, drop } = met();
      say(KEYS_SAID, [port], frame.contentWindow, origin);
      say(KEYS_SAID, [port]);
      expect(port.postMessage, origin).not.toHaveBeenCalled();
      drop();
    }
  });

  it("does not take another frame's port for this one's", () => {
    const { port, say, drop } = met();
    const other = document.createElement("iframe");
    document.body.append(other);
    say(KEYS_SAID, [{ postMessage: vi.fn() }], other.contentWindow);
    say(KEYS_SAID, [port]);
    expect(port.postMessage).toHaveBeenCalledOnce();
    drop();
  });

  it("presses nothing for a frame the person is not in, nor for one let go", () => {
    const { port, say, heard, focused, inFront, drop } = met();
    say(KEYS_SAID, [port]);
    inFront.mockReturnValue(false);
    port.onmessage?.({ data: "palette" });
    inFront.mockReturnValue(true);
    focused(false);
    port.onmessage?.({ data: "palette" });
    expect(heard).not.toHaveBeenCalled();
    drop();
    expect(port.close).toHaveBeenCalled();
  });
});
