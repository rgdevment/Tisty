import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  CATCHES,
  LETS_CALENDARS,
  letsThrough,
  whenCalendarsHover,
  whenFilesLand,
} from "../dropped";

type Payload =
  | { type: "enter"; paths: string[]; position: { x: number; y: number } }
  | { type: "over"; position: { x: number; y: number } }
  | { type: "drop"; paths: string[]; position: { x: number; y: number } }
  | { type: "leave" };

const webview = vi.hoisted(() => ({
  fire: (_p: Payload) => {},
}));

vi.mock("@tauri-apps/api/webview", () => ({
  getCurrentWebview: () => ({
    onDragDropEvent: (handler: (e: { payload: Payload }) => void) => {
      webview.fire = (payload) => handler({ payload });
      return Promise.resolve(() => {});
    },
  }),
}));

const target = (lets: boolean) => {
  const box = document.createElement("div");
  box.setAttribute(CATCHES, "");
  if (lets) box.setAttribute(LETS_CALENDARS, "");
  document.body.append(box);
  return box;
};

let looked: Element | null = null;
beforeEach(() => {
  document.elementFromPoint = (() => looked) as typeof document.elementFromPoint;
});

afterEach(() => {
  document.body.innerHTML = "";
  looked = null;
});

const settled = () => new Promise((done) => setTimeout(done, 0));
const at = { x: 10, y: 10 };

describe("a target that lets calendars through", () => {
  it("lets through only a drop of calendars alone", () => {
    const lets = target(true);
    expect(letsThrough(lets, ["/a.ics", "/b.ICAL"])).toBe(true);
    expect(letsThrough(lets, ["/a.ics", "/b.png"])).toBe(false);
    expect(letsThrough(lets, [])).toBe(false);
    expect(letsThrough(target(false), ["/a.ics"])).toBe(false);
    expect(letsThrough(null, ["/a.ics"])).toBe(false);
  });

  it("sends a calendar dropped on it to the loose path", async () => {
    looked = target(true);
    const caught = vi.fn();
    const loose = vi.fn();
    whenFilesLand(caught, loose);
    await settled();

    webview.fire({ type: "enter", paths: ["/a.ics"], position: at });
    expect(looked.classList.contains("catching")).toBe(false);
    webview.fire({ type: "drop", paths: ["/a.ics"], position: at });

    expect(loose).toHaveBeenCalledWith(["/a.ics"]);
    expect(caught).not.toHaveBeenCalled();
  });

  it("still catches a picture dropped on it", async () => {
    looked = target(true);
    const caught = vi.fn();
    const loose = vi.fn();
    whenFilesLand(caught, loose);
    await settled();

    webview.fire({ type: "enter", paths: ["/a.png"], position: at });
    expect(looked.classList.contains("catching")).toBe(true);
    webview.fire({ type: "drop", paths: ["/a.png"], position: at });

    expect(caught).toHaveBeenCalledWith(looked, ["/a.png"], expect.anything());
    expect(loose).not.toHaveBeenCalled();
  });

  it("still catches a calendar mixed with a picture", async () => {
    looked = target(true);
    const caught = vi.fn();
    whenFilesLand(caught, vi.fn());
    await settled();

    webview.fire({ type: "drop", paths: ["/a.ics", "/a.png"], position: at });

    expect(caught).toHaveBeenCalled();
  });

  it("shows the hint over it while only calendars are carried", async () => {
    looked = target(true);
    const hover = vi.fn();
    whenCalendarsHover(hover);
    await settled();

    webview.fire({ type: "enter", paths: ["/a.ics"], position: at });

    expect(hover).toHaveBeenLastCalledWith(true);
  });

  it("does not show the hint over it once a picture comes along", async () => {
    looked = target(true);
    const hover = vi.fn();
    whenCalendarsHover(hover);
    await settled();

    webview.fire({ type: "enter", paths: ["/a.ics", "/a.png"], position: at });

    expect(hover).toHaveBeenLastCalledWith(false);
  });

  it("does not show the hint over a target that does not let them through", async () => {
    looked = target(false);
    const hover = vi.fn();
    whenCalendarsHover(hover);
    await settled();

    webview.fire({ type: "enter", paths: ["/a.ics"], position: at });

    expect(hover).toHaveBeenLastCalledWith(false);
  });
});
