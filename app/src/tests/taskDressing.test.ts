import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { PlacedNear } from "../placing";
import { type Reaching, worn } from "../ui/dressing";
import { wornLaid } from "../ui/pageDressing";
import { opened } from "../ui/pageNodes";
import { patched } from "../ui/pagePatching";
import { placesSettled } from "../ui/pagePlaces";
import { type Hands, type Writer, wordsLeft, writerOf } from "../ui/pageWriter";
import { type PageWriting, writtenOn } from "../ui/pageWriting";
import drawn from "./fixtures/taskDressing.json";

// Drawn by the core's own placing bridge: a task's page, and each edit both drawn whole and laid as its blocks.
type Edited = {
  readonly name: string;
  readonly t1: string;
  readonly from: number;
  readonly removed: number;
  readonly added: number;
  readonly near: PlacedNear;
  readonly html1: string;
};

vi.mock("../inUse", async (original) => ({
  ...(await original<typeof import("../inUse")>()),
  serve: (reference: string) => Promise.resolve(`C:/kept/${reference}`),
}));

vi.mock("@tauri-apps/api/core", async (original) => ({
  ...(await original<typeof import("@tauri-apps/api/core")>()),
  convertFileSrc: (path: string) => `asset://${path}`,
}));

const EDITS = drawn.edits as unknown as readonly Edited[];
const editOf = (name: string) => EDITS.find((one) => one.name === name) as Edited;

const reachOf = (body: string) =>
  ({
    body,
    onBegin: () => {},
    onPart: () => {},
    stepDates: { said: {}, steps: [] },
  }) as unknown as Reaching;

const live = () => true;
let writer: Writer | null = null;
let writing: PageWriting | null = null;

// Each element told by its name and its attributes in order, so two drawings compare by what they hold.
const shapeOf = (one: Node): string => {
  if (one.nodeType === Node.TEXT_NODE) return JSON.stringify((one as Text).data);
  if (one.nodeType !== Node.ELEMENT_NODE) return "";
  const element = one as Element;
  const named = element
    .getAttributeNames()
    .sort()
    .map((name) => `${name}=${JSON.stringify(element.getAttribute(name))}`);
  const inner = Array.from(element.childNodes, shapeOf).filter(Boolean);
  return `<${element.tagName.toLowerCase()} ${named.join(" ")}>${inner.join("")}</>`;
};

const sheet = () => document.querySelector(".page") as Element;

const wholeOf = (one: Edited) => {
  document.body.innerHTML = `<article class="page">${one.html1}</article>`;
  worn(document, live, reachOf(one.t1));
  return shapeOf(sheet());
};

const laidOf = (one: Edited) => {
  document.body.innerHTML = `<article class="page">${drawn.html0}</article>`;
  worn(document, live, reachOf(drawn.t0));
  const by = one.added - one.removed;
  const laid = patched(sheet(), one.near, by, [one.from, one.from + one.removed]);
  expect(laid).not.toBeNull();
  // Keys typed since outran the core: the page shows the words laid, not the newest ones.
  writer = writerOf(document, { text: () => `Más palabras antes.\n\n${one.t1}` } as Hands);
  writer.laidFrom = one.t1;
  // The frame's drawing is still the one before the key, as while keys are typed.
  wornLaid(document, laid ?? [], live, reachOf(drawn.t0));
  placesSettled(document);
  return shapeOf(sheet());
};

beforeEach(() => {
  document.documentElement.classList.add("untitled");
});

afterEach(() => {
  writing?.stop();
  writing = null;
  if (writer) wordsLeft(writer);
  writer = null;
  document.documentElement.classList.remove("untitled");
  document.body.innerHTML = "";
});

describe("a task's page laid block by block", () => {
  it.each(EDITS)("is dressed as the whole drawing dresses it after $name", (one) => {
    expect(laidOf(one)).toBe(wholeOf(one));
  });

  it("holds every dressing the comparison is about", () => {
    laidOf(editOf("enter"));
    const page = sheet();
    expect(page.querySelectorAll(".hint, .hint-gone").length).toBeGreaterThan(0);
    expect(page.querySelector(":scope > .add-step")).not.toBeNull();
    expect(page.querySelector(":scope > .add-section")).not.toBeNull();
    expect(page.querySelector("li.task > .to-part")).not.toBeNull();
    expect(page.querySelector(".drop-section")).not.toBeNull();
    expect(
      (page.querySelector(":scope > ul") as HTMLElement).style.getPropertyValue("--done"),
    ).toBe("25%");
  });

  it("would differ without the dressing laid again", () => {
    const dash = editOf("dash");
    document.body.innerHTML = `<article class="page">${drawn.html0}</article>`;
    worn(document, live, reachOf(drawn.t0));
    const laid = patched(sheet(), dash.near, dash.added - dash.removed, [dash.from, dash.from]);
    placesSettled(document);
    expect(laid).not.toBeNull();
    expect(shapeOf(sheet())).not.toBe(wholeOf(dash));
  });

  // Through the writer itself: the key laid by the page, dressed by the frame's own hands, opened as the page opens it.
  it.each(EDITS)("is laid by the writer as the whole drawing lays it after $name", async (one) => {
    document.body.innerHTML = `<article class="page">${one.html1}</article>`;
    worn(document, live, reachOf(one.t1));
    opened(document);
    const whole = shapeOf(sheet());
    document.body.innerHTML = `<article class="page">${drawn.html0}</article>`;
    worn(document, live, reachOf(drawn.t0));
    let text = drawn.t0;
    let dressings = 0;
    writing = writtenOn(document, {
      text: () => text,
      write: (next) => {
        text = next;
      },
      shown: () => {},
      redraw: () => {},
      near: () => Promise.resolve(one.near),
      // The frame's drawing stays the one before the key, as it does while keys are laid as blocks.
      dressed: (_sheet, laid) => {
        dressings += 1;
        wornLaid(document, laid, live, reachOf(drawn.t0));
      },
      translator: { fromHtml: async () => "", fromText: async () => null },
      ask: () => {},
      blocks: () => {},
      acts: () => {},
    });
    writing.drawn();
    writing.rewrite(one.t1);
    await vi.waitFor(() => expect(dressings).toBe(1));
    placesSettled(document);
    expect(text).toBe(one.t1);
    expect(shapeOf(sheet())).toBe(whole);
  });
});
