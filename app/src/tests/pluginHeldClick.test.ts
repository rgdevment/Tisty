import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Bridge } from "../plugins/bridge";
import { HELD_AT_MOST_MS, holdsClicks } from "../plugins/heldClick";

const ONCE = { clickAsksFrame: 1, clickFocusesButton: true } as const;
let answers: (() => void)[] = [];
let frame: HTMLIFrameElement;
let button: HTMLButtonElement;
let letGo = () => {};
const heard = vi.fn();
const bridge = { stopped: false, heard: true, call: vi.fn() };

const mouse = (type: string, target: Element, more: MouseEventInit = {}) => {
  const event = new MouseEvent(type, { bubbles: true, cancelable: true, ...more });
  target.dispatchEvent(event);
  return event;
};
const passes = (ms = 0) => vi.advanceTimersByTimeAsync(ms);

beforeEach(() => {
  vi.useFakeTimers();
  answers = [];
  document.body.innerHTML =
    '<iframe tabindex="0"></iframe><button><b>Tasks</b></button><input /><p>words</p>';
  frame = document.querySelector("iframe") as HTMLIFrameElement;
  button = document.querySelector("button") as HTMLButtonElement;
  heard.mockReset();
  button.addEventListener("click", heard);
  Object.assign(bridge, { stopped: false, heard: true });
  bridge.call.mockReset().mockImplementation(
    () =>
      new Promise<void>((done) => {
        answers.push(done);
      }),
  );
  letGo = holdsClicks(frame, bridge as unknown as Bridge, ONCE);
  frame.focus();
});
afterEach(() => {
  letGo();
  vi.useRealTimers();
});

describe("a click outside a plugin's frame that has the keys", () => {
  it("leaves the focus in the frame until it answers, and then goes on", async () => {
    expect(mouse("mousedown", button).defaultPrevented).toBe(true);
    mouse("click", button, { ctrlKey: true, detail: 1 });
    await passes(5);
    expect(heard).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(frame);

    answers[0]();
    await passes();

    expect(document.activeElement).toBe(button);
    expect(heard).toHaveBeenCalledTimes(1);
    expect(heard.mock.calls[0][0]).toMatchObject({ ctrlKey: true, detail: 1 });
  });

  it("goes on by itself when the frame answers before the button is up", async () => {
    mouse("mousedown", button);
    answers[0]();
    await passes();
    expect(document.activeElement).toBe(button);

    mouse("click", button);

    expect(heard).toHaveBeenCalledTimes(1);
  });

  it("asks again when the first answer comes late, since the keys may come after it", async () => {
    mouse("mousedown", button);
    mouse("click", button);
    await passes(150);
    answers[0]();
    await passes(79);
    expect(heard).not.toHaveBeenCalled();
    await passes(1);
    expect(answers).toHaveLength(2);

    answers[1]();
    await passes();

    expect(heard).toHaveBeenCalledTimes(1);
  });

  it("asks again when the press itself came late, though the frame answers at once", async () => {
    await passes(200);
    const press = new MouseEvent("mousedown", { bubbles: true, cancelable: true });
    Object.defineProperty(press, "timeStamp", { value: performance.now() - 100 });
    button.dispatchEvent(press);
    mouse("click", button);
    answers[0]();
    await passes(79);
    expect(heard).not.toHaveBeenCalled();
    await passes(1);

    answers[1]();
    await passes();

    expect(heard).toHaveBeenCalledTimes(1);
  });

  it("asks twice where the system wants it, though the frame answers at once both times", async () => {
    letGo();
    letGo = holdsClicks(frame, bridge as unknown as Bridge, { ...ONCE, clickAsksFrame: 2 });
    mouse("mousedown", button);
    mouse("click", button);
    answers[0]();
    await passes(79);
    expect(heard).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(frame);
    await passes(1);
    expect(answers).toHaveLength(2);

    answers[1]();
    await passes();

    expect(heard).toHaveBeenCalledTimes(1);
    expect(bridge.call).toHaveBeenCalledTimes(2);
  });

  // Where WebKit on a Mac was seen to leave the focus after a plain click.
  it.each([
    ["<button>x</button>", "BODY"],
    ["<a href='#x'>x</a>", "BODY"],
    ["<div role='button'>x</div>", "BODY"],
    ["<button tabindex='0'>x</button>", "BUTTON"],
    ["<button tabindex='-1'>x</button>", "BUTTON"],
    ["<div role='tab' tabindex='-1'>x</div>", "DIV"],
    ["<details><summary>x</summary></details>", "SUMMARY"],
    ["<section tabindex='-1'><button>x</button></section>", "SECTION"],
  ])("leaves the focus where a click does when it focuses no button: %s", async (html, where) => {
    letGo();
    letGo = holdsClicks(frame, bridge as unknown as Bridge, { ...ONCE, clickFocusesButton: false });
    const room = document.createElement("div");
    room.innerHTML = html;
    document.body.append(room);
    const control = room.querySelector("button, a, summary, [role]") as HTMLElement;
    const clicked = vi.fn((event: Event) => event.preventDefault());
    control.addEventListener("click", clicked);
    mouse("mousedown", control);
    mouse("click", control);
    answers[0]();
    await passes();

    expect(document.activeElement?.tagName).toBe(where);
    expect(clicked).toHaveBeenCalledTimes(1);
    expect(room.innerHTML).toBe(html.replace(/'/g, '"'));
  });

  it("never waits for good on a frame that does not answer", async () => {
    mouse("mousedown", button);
    mouse("click", button);

    await passes(HELD_AT_MOST_MS);

    expect(heard).toHaveBeenCalledTimes(1);
    expect(document.activeElement).toBe(button);
  });

  it("reaches what was pressed inside the button, once however many times it is pressed", async () => {
    const inside = button.querySelector("b") as HTMLElement;
    for (const detail of [1, 2, 3]) {
      expect(mouse("mousedown", inside).defaultPrevented).toBe(true);
      mouse("click", inside, { detail });
    }

    await passes(HELD_AT_MOST_MS);

    expect(heard.mock.calls.map(([event]) => [event.target, event.detail])).toEqual([[inside, 1]]);
  });

  it("gives each button its click, in order, when another was pressed meanwhile", async () => {
    const other = document.createElement("button");
    const order: string[] = [];
    document.body.append(other);
    button.addEventListener("click", () => order.push("first"));
    other.addEventListener("click", () => order.push("other"));
    for (const one of [button, other, button]) {
      mouse("mousedown", one);
      mouse("click", one);
    }
    await passes(HELD_AT_MOST_MS);

    expect(order).toEqual(["first", "other"]);
    expect(document.activeElement).toBe(button);
  });

  it("goes on at once and once when the plugin is stopped while it waits", async () => {
    mouse("mousedown", button);
    mouse("click", button);
    letGo();
    bridge.stopped = true;
    bridge.call.mockRejectedValue(new Error("stopped"));
    answers[0]();
    await passes();

    expect(heard).toHaveBeenCalledTimes(1);
    mouse("click", button);
    expect(heard).toHaveBeenCalledTimes(2);
  });

  it("lets a field pressed while it waits take the caret, and gives the focus to nobody else", async () => {
    const field = document.querySelector("input") as HTMLInputElement;
    const clicked = vi.fn();
    field.addEventListener("click", clicked);
    mouse("mousedown", button);
    mouse("click", button);
    expect(mouse("mousedown", field).defaultPrevented).toBe(false);
    field.focus();
    expect(mouse("click", field).defaultPrevented).toBe(false);
    expect(clicked).toHaveBeenCalledTimes(1);
    answers[0]();
    await passes();

    expect(document.activeElement).toBe(field);
    expect(heard).toHaveBeenCalledTimes(1);
  });

  it("never brings back a click another part of the window had swallowed", async () => {
    letGo();
    const swallow = (event: Event) => {
      event.preventDefault();
      event.stopPropagation();
    };
    window.addEventListener("click", swallow, true);
    letGo = holdsClicks(frame, bridge as unknown as Bridge, ONCE);
    mouse("mousedown", button);
    mouse("click", button);
    window.removeEventListener("click", swallow, true);
    answers[0]();
    await passes();

    expect(heard).not.toHaveBeenCalled();
  });

  it.each([
    ['<div role="row"><input /></div>', "input"],
    ['<div draggable="true"><button>Page</button></div>', "button"],
    ['<button><span draggable="true">Page</span></button>', "span"],
  ])("leaves alone %s", (html, where) => {
    const room = document.createElement("div");
    room.innerHTML = html;
    document.body.append(room);

    expect(mouse("mousedown", room.querySelector(where) as Element).defaultPrevented).toBe(false);
    expect(bridge.call).not.toHaveBeenCalled();
  });

  it("reaches the button when it was pressed on its words and let go beside them", async () => {
    mouse("mousedown", button.querySelector("b") as HTMLElement);
    mouse("click", button);
    answers[0]();
    await passes();

    expect(heard).toHaveBeenCalledTimes(1);
  });

  it.each(["input", "p"])("leaves alone a press on %s, where it puts the caret", (where) => {
    const event = mouse("mousedown", document.querySelector(where) as Element);

    expect(event.defaultPrevented).toBe(false);
    expect(bridge.call).not.toHaveBeenCalled();
  });

  it("does nothing when the keys are elsewhere, the plugin is stopped or it was let go", () => {
    button.focus();
    expect(mouse("mousedown", button).defaultPrevented).toBe(false);
    frame.focus();
    bridge.stopped = true;
    expect(mouse("mousedown", button).defaultPrevented).toBe(false);
    bridge.stopped = false;
    letGo();
    expect(mouse("mousedown", button).defaultPrevented).toBe(false);
  });
});
