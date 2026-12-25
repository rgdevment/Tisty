import { afterEach, beforeEach, describe, expect, it, onTestFinished, vi } from "vitest";
import type { KeysKept } from "../plugins/keysKept";

let kept: typeof import("../plugins/keysKept");
const stops: (() => void)[] = [];
const insisted = vi.fn();

const passed = (ms: number) => vi.advanceTimersByTime(ms);
const sealed = (into: Element = document.body) => {
  const frame = document.createElement("iframe");
  into.append(frame);
  Object.defineProperty(frame, "contentDocument", { get: () => null });
  return frame;
};
const guarded = (into?: Element, trusted = false) => {
  const frame = sealed(into);
  const keys = kept.keysKept(frame, trusted, insisted);
  stops.push(keys.stop);
  return { frame, keys };
};
const add = <K extends keyof HTMLElementTagNameMap>(tag: K, into: Element = document.body) => {
  const one = document.createElement(tag);
  into.append(one);
  return one;
};
const writing = () => {
  const field = add("input");
  field.focus();
  passed(10);
  return field;
};
const takes = ({ frame, keys }: { frame: HTMLElement; keys: KeysKept }) => {
  frame.focus();
  keys.turned();
  passed(100);
};
const has = () => document.activeElement;
const down = (on: Element) => on.dispatchEvent(new Event("pointerdown", { bubbles: true }));
const tab = () => window.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab" }));

beforeEach(async () => {
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "performance"] });
  vi.spyOn(document, "hasFocus").mockReturnValue(true);
  insisted.mockClear();
  vi.resetModules();
  kept = await import("../plugins/keysKept");
});
afterEach(() => {
  for (const stop of stops.splice(0)) stop();
  document.body.replaceChildren();
  vi.restoreAllMocks();
  vi.useRealTimers();
});

describe("a frame that takes the keys by itself", () => {
  it("gives them back to the field the person was writing in, once it had its moment", () => {
    const one = guarded();
    const field = writing();

    one.frame.focus();
    one.keys.turned();
    passed(99);
    expect(has()).toBe(one.frame);
    passed(1);

    expect(has()).toBe(field);
  });

  it("gives them back to the words of a sheet in a frame of Tisty's own", () => {
    const one = guarded();
    const sheet = add("iframe");
    const page = sheet.contentDocument as Document;
    const words = page.createElement("div");
    words.setAttribute("contenteditable", "true");
    words.tabIndex = 0;
    page.body.append(words);
    one.keys.turned();
    words.focus();
    one.keys.turned();
    passed(10);
    const returned = vi.spyOn(words, "focus");

    takes(one);

    expect(returned).toHaveBeenCalledExactlyOnceWith({ preventScroll: true });
  });

  it("gives them back to another plugin's frame the person was in", () => {
    const mine = guarded();
    const theirs = guarded();
    kept.givesTheKeys(mine.frame);
    passed(10);

    takes(theirs);

    expect(has()).toBe(mine.frame);
  });

  it.each([
    ["the person pressed inside it", (one: ReturnType<typeof guarded>) => one.keys.pressed()],
    ["the person went there with Tab", () => tab()],
    ["a frame said the person walked there", () => kept.walks()],
    ["the person pressed on the frame", (one: ReturnType<typeof guarded>) => down(one.frame)],
  ])("keeps them when %s", (_why, meant) => {
    const one = guarded();
    writing();

    meant(one);
    takes(one);

    expect(has()).toBe(one.frame);
  });

  it("looks again when the focus moves from one frame to another after its word came", () => {
    const mine = guarded();
    const theirs = guarded();
    kept.givesTheKeys(mine.frame);
    passed(10);

    theirs.keys.turned();
    theirs.frame.focus();
    passed(129);
    expect(has()).toBe(theirs.frame);
    passed(1);

    expect(has()).toBe(mine.frame);
  });

  it.each([
    ["keeps them once the person was on nothing for a moment that lasted", 130, false],
    ["gives them back when the focus was nowhere only on its way", 129, true],
  ])("%s", (_what, nowhere, back) => {
    const one = guarded();
    const field = writing();

    field.blur();
    one.keys.turned();
    passed(nowhere);
    takes(one);

    expect(has()).toBe(back ? field : one.frame);
  });

  it("keeps them when Tisty gives them", () => {
    const one = guarded();
    writing();

    kept.givesTheKeys(one.frame);
    one.keys.turned();
    passed(100);

    expect(has()).toBe(one.frame);
  });

  it("keeps them when the press lands on what stands around the frame", () => {
    const holder = add("div");
    const around = add("p", holder);
    const one = guarded(holder);
    writing();

    down(around);
    takes(one);

    expect(has()).toBe(one.frame);
  });

  it("gives them back when the press lands outside what holds the frame", () => {
    const holder = add("div");
    const outside = add("p");
    const one = guarded(holder);
    const field = writing();

    down(outside);
    takes(one);

    expect(has()).toBe(field);
  });

  it.each([
    ["a button", () => add("button").focus()],
    ["nothing", () => (document.activeElement as HTMLElement | null)?.blur()],
  ])("keeps them when the person was on %s", (_where, stand) => {
    const one = guarded();
    stand();
    one.keys.turned();
    passed(10);

    takes(one);

    expect(has()).toBe(one.frame);
  });

  it("keeps them when the field is gone", () => {
    const one = guarded();
    const field = writing();

    one.frame.focus();
    one.keys.turned();
    field.remove();
    passed(100);

    expect(has()).toBe(one.frame);
  });

  it("has them again when word of a press comes late, and that does not count against it", () => {
    const one = guarded();
    const field = writing();
    takes(one);
    expect(has()).toBe(field);

    passed(1_500);
    one.keys.pressed();

    expect(has()).toBe(one.frame);
  });

  it("is not counted as hurrying for the time whose press was told late", () => {
    const one = guarded();
    const field = writing();
    takes(one);
    one.keys.pressed();
    expect(has()).toBe(one.frame);

    for (let turn = 0; turn < 3; turn += 1) {
      field.focus();
      passed(10);
      takes(one);
      expect(has()).toBe(field);
    }

    expect(insisted).not.toHaveBeenCalled();
  });

  it("does not have them again when word of a press comes too late", () => {
    const one = guarded();
    const field = writing();
    takes(one);

    passed(2_000);
    one.keys.pressed();

    expect(has()).toBe(field);
  });

  it("is not let in by a press from before the person went elsewhere", () => {
    const one = guarded();
    writing();
    one.keys.pressed();
    passed(10);
    const other = writing();

    takes(one);

    expect(has()).toBe(other);
  });

  const times = (one: ReturnType<typeof guarded>, many: number, apart: number) => {
    for (let turn = 0; turn < many; turn += 1) {
      passed(apart);
      takes(one);
    }
  };

  it("is told on once when it hurries back a third time, within a second each", () => {
    const one = guarded();
    writing();

    times(one, 3, 999);
    expect(insisted).not.toHaveBeenCalled();
    times(one, 1, 999);

    expect(insisted).toHaveBeenCalledOnce();
  });

  it("is not told on for hurrying when it lets a second pass each time", () => {
    const one = guarded();
    const field = writing();

    times(one, 6, 1_000);

    expect(has()).toBe(field);
    expect(insisted).not.toHaveBeenCalled();
  });

  it("is not told on when its hurried times are more than ten seconds apart", () => {
    const one = guarded();
    writing();

    for (let round = 0; round < 3; round += 1) {
      times(one, 1, 11_000);
      times(one, 1, 10);
    }

    expect(insisted).not.toHaveBeenCalled();
  });

  it("is given the keys back ten times in a minute at a slow pace, and told on the eleventh", () => {
    const one = guarded();
    const field = writing();

    times(one, 10, 1_500);
    expect(insisted).not.toHaveBeenCalled();
    times(one, 1, 1_500);

    expect(has()).toBe(field);
    expect(insisted).toHaveBeenCalledOnce();
  });

  it("is never told on at a pace that stays under ten a minute", () => {
    const one = guarded();
    const field = writing();

    times(one, 25, 7_000);

    expect(has()).toBe(field);
    expect(insisted).not.toHaveBeenCalled();
  });

  it("has one time less against it for a press told late", () => {
    const one = guarded();
    const field = writing();
    times(one, 10, 1_500);

    one.keys.pressed();
    field.focus();
    times(one, 1, 1_500);

    expect(has()).toBe(field);
    expect(insisted).not.toHaveBeenCalled();
  });

  it("keeps them always when it is one of Tisty's own", () => {
    const one = guarded(undefined, true);
    writing();

    takes(one);

    expect(has()).toBe(one.frame);
    expect(insisted).not.toHaveBeenCalled();
  });

  it("gives them back to one of Tisty's own when it takes them from it", () => {
    const ours = guarded(undefined, true);
    const theirs = guarded();
    writing();
    takes(ours);
    passed(10);

    takes(theirs);

    expect(has()).toBe(ours.frame);
  });

  it.each([
    ["before it took them", true],
    ["while it was being judged", false],
  ])("is left alone once let go %s", (_when, before) => {
    const one = guarded();
    writing();

    if (before) one.keys.stop();
    one.frame.focus();
    one.keys.turned();
    if (!before) one.keys.stop();
    passed(100);

    expect(has()).toBe(one.frame);
  });

  it("is left alone while another program is in front", () => {
    const one = guarded();
    writing();
    vi.mocked(document.hasFocus).mockReturnValue(false);

    takes(one);

    expect(has()).toBe(one.frame);
  });
});

describe("the last frame gone", () => {
  it("leaves nothing waiting, whether the person was between places or the frame had just come in", () => {
    const one = guarded();
    const field = writing();
    field.blur();
    window.dispatchEvent(new Event("blur"));
    expect(vi.getTimerCount()).toBeGreaterThan(0);
    one.keys.stop();
    expect(vi.getTimerCount()).toBe(0);

    const other = guarded();
    field.focus();
    other.frame.focus();
    other.keys.turned();
    other.keys.stop();
    passed(30);
    expect(vi.getTimerCount()).toBe(0);
  });

  it("starts nothing for what the person does with no frame to watch", () => {
    const one = guarded();
    const field = writing();
    one.keys.stop();
    field.blur();
    window.dispatchEvent(new Event("blur"));
    expect(vi.getTimerCount()).toBe(0);
  });
});

describe("a wait that outlives the page it began on", () => {
  const taken = (ms: number) => {
    vi.stubGlobal("document", undefined);
    try {
      passed(ms);
    } finally {
      vi.unstubAllGlobals();
    }
  };

  it("throws nothing when the person was between places", () => {
    guarded();
    const field = writing();
    field.blur();
    window.dispatchEvent(new Event("blur"));

    expect(() => taken(200)).not.toThrow();
  });

  it("throws nothing when a frame had just said the keys turned", () => {
    const one = guarded();
    one.keys.turned();

    expect(() => taken(200)).not.toThrow();
  });

  it("still gives the keys back when a frame was being judged", () => {
    const one = guarded();
    const field = writing();
    one.frame.focus();
    window.dispatchEvent(new Event("focus"));

    expect(() => taken(100)).not.toThrow();

    expect(has()).toBe(field);
  });
});

describe("a frame inside a page of Tisty's own", () => {
  type Look = (one: ReturnType<typeof guarded>, page: Document) => unknown;
  it.each<[string, Look]>([
    [
      "the inner page hears them leave",
      (_, page) => page.defaultView?.dispatchEvent(new Event("blur")),
    ],
    ["a frame says they turned", (one) => one.keys.turned()],
    ["another frame comes to be kept", (_, page) => guarded(page.body)],
  ])("looks from the top page when %s", (_when, look) => {
    let deaf = false;
    const unheard = (event: Event) => deaf && event.stopImmediatePropagation();
    window.addEventListener("focusin", unheard, true);
    window.addEventListener("focus", unheard, true);
    onTestFinished(() => {
      window.removeEventListener("focusin", unheard, true);
      window.removeEventListener("focus", unheard, true);
    });
    const page = add("iframe").contentDocument as Document;
    const words = page.createElement("input");
    page.body.append(words);
    const one = guarded(page.body);
    words.focus();
    passed(10);

    deaf = true;
    const field = add("input");
    field.focus();
    look(one, page);
    passed(10);
    deaf = false;
    takes(one);

    expect(has()).toBe(field);
  });
});
