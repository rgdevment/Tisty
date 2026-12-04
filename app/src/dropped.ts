import { getCurrentWebview } from "@tauri-apps/api/webview";
import { platform } from "tisty-platform";

export const CATCHES = "data-catches-files";
export const LETS_CALENDARS = "data-lets-calendars";

type Caught = (target: Element, paths: string[], at: { left: number; top: number }) => void;

type Landing = (written: string) => boolean;

type Catching = (at?: { left: number; top: number }) => Landing;

const takers = new WeakMap<Element, Catching>();

export function takesFiles(target: Element, catching: Catching): () => void {
  takers.set(target, catching);
  return () => {
    if (takers.get(target) === catching) takers.delete(target);
  };
}

export const caughtBy = (target: Element, at?: { left: number; top: number }): Landing | null =>
  takers.get(target)?.(at) ?? null;

export const asCss = (x: number, y: number, css: boolean, scale: number): [number, number] =>
  css ? [x, y] : [x / (scale || 1), y / (scale || 1)];

export const CALENDAR = /\.(ics|ical)$/i;

const inCss = (x: number, y: number) =>
  asCss(x, y, platform.abilities.dropInCss, window.devicePixelRatio);

const caughtAt = (x: number, y: number): Element | null => {
  const [left, top] = inCss(x, y);
  return document.elementFromPoint(left, top)?.closest(`[${CATCHES}]`) ?? null;
};

export const letsThrough = (target: Element | null, paths: readonly string[]): boolean =>
  Boolean(target?.hasAttribute(LETS_CALENDARS)) &&
  paths.length > 0 &&
  paths.every((one) => CALENDAR.test(one));

const catching = (x: number, y: number, paths: readonly string[]): Element | null => {
  const target = caughtAt(x, y);
  return letsThrough(target, paths) ? null : target;
};

// Away from a document a calendar brings tasks, so while one is carried there the window says so.
export function whenCalendarsHover(onHover: (on: boolean) => void): () => void {
  let stop: (() => void) | undefined;
  let live = true;
  let carried: readonly string[] = [];
  getCurrentWebview()
    .onDragDropEvent(({ payload }) => {
      if (payload.type === "enter") carried = payload.paths;
      const over = payload.type === "enter" || payload.type === "over";
      const calendars = carried.some((one) => CALENDAR.test(one));
      onHover(over && calendars && !catching(payload.position.x, payload.position.y, carried));
    })
    .then((off) => {
      if (!live) return off();
      stop = off;
    });
  return () => {
    live = false;
    stop?.();
  };
}

export function whenFilesLand(onCaught: Caught, onLoose?: (paths: string[]) => void): () => void {
  let stop: (() => void) | undefined;
  let live = true;
  let carried: readonly string[] = [];

  const paint = (target: Element | null) => {
    document.querySelectorAll(`[${CATCHES}].catching`).forEach((one) => {
      if (one !== target) one.classList.remove("catching");
    });
    target?.classList.add("catching");
  };

  getCurrentWebview()
    .onDragDropEvent(({ payload }) => {
      if (payload.type === "enter") carried = payload.paths;
      if (payload.type === "enter" || payload.type === "over") {
        paint(catching(payload.position.x, payload.position.y, carried));
        return;
      }
      if (payload.type !== "drop") {
        paint(null);
        return;
      }
      const target = catching(payload.position.x, payload.position.y, payload.paths);
      const [left, top] = inCss(payload.position.x, payload.position.y);
      paint(null);
      if (target && payload.paths.length) onCaught(target, payload.paths, { left, top });
      else if (payload.paths.length) onLoose?.(payload.paths);
    })
    .then((off) => {
      if (!live) return off();
      stop = off;
    });

  return () => {
    live = false;
    stop?.();
    paint(null);
  };
}
