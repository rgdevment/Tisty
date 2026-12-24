import assert from "node:assert/strict";
import type { TestContext } from "node:test";
import type { Frame, Locator } from "playwright-core";
import type { DocCard, DocRead, IdeaMark, MarkedIdea, TaskRead } from "tisty-api";
import { refuses, tisty } from "../sdk/simulated.mjs";

export const SHOWN = "2026-01-01-sheet.md";
export const BREAD = "2026-12-20 09:30 · teal";
export const MILK = "2026-12-21 10:15 · coral";
export const PAUSE_MS = 700;
export const SENT_FOR_MS = 8_000;

export const idea = (heading: string, text: string) => `> [!IDEA] ${heading}\n> ${text}\n`;
export const wall = (...ideas: readonly string[]) => `# Ideas\n\n${ideas.join("\n")}`;
export const TWO = wall(idea(BREAD, "Bread"), idea(MILK, "Milk"));

export const mark = (heading: string, text: string, more: Partial<IdeaMark> = {}): MarkedIdea => ({
  heading,
  text,
  mark: {
    at: "2026-12-21T12:00:00Z",
    said: "Already bought",
    via: "Robin",
    reason: "obsolete",
    instead: null,
    ...more,
  },
});

export const doc = (id: string, title: string, more: Partial<DocCard> = {}): DocCard =>
  ({
    id,
    title,
    pageOf: null,
    changedAt: "2026-12-01T10:00:00Z",
    locked: false,
    archived: false,
    ...more,
  }) as DocCard;

/** A Tisty with one sheet of ideas, which keeps what the plugin writes and says no to a stale print. */
export function kept(text: string, marks: readonly MarkedIdea[] = []) {
  const sheet = { text, marks: [...marks], turn: 0 };
  const print = () => String(sheet.turn).padStart(64, "0");
  const write = (next: string) => {
    sheet.text = next;
    sheet.turn += 1;
    return { id: SHOWN, print: print() };
  };
  const without = (heading: string) =>
    sheet.text
      .split(/(?=> \[!IDEA\])/)
      .filter((one) => !one.startsWith(`> [!IDEA] ${heading}\n`))
      .join("");
  return {
    sheet,
    write,
    answers: {
      "docs.get": (): DocRead => ({
        id: SHOWN,
        title: "Ideas",
        kind: "ideas",
        pageOf: null,
        folder: null,
        language: null,
        tags: [],
        createdAt: null,
        changedAt: null,
        archived: false,
        flagged: false,
        locked: false,
        print: print(),
        body: { text: sheet.text, cut: false },
        next: null,
        ideasFlagged: sheet.marks,
      }),
      "docs.update": (asked: { text: string; print: string }) =>
        asked.print === print() ? write(asked.text) : refuses("changed")(),
      "docs.moveEntry": ({ heading }: { heading: string }) => {
        write(without(heading));
        return { id: "made", removed: true, title: "Milk" };
      },
      "docs.unflag": ({ heading }: { heading: string }) => {
        sheet.marks = sheet.marks.filter((one) => one.heading !== heading);
        return { id: SHOWN, print: print() };
      },
      "docs.list": { items: [doc("trips", "Trips"), doc("home", "Home")], next: null },
      "tasks.get": { id: "task", title: "Buy milk" } as TaskRead,
    },
  };
}

export async function opened(
  t: TestContext,
  { answers }: ReturnType<typeof kept>,
  how: Parameters<typeof tisty>[1] = {},
) {
  const mine = await tisty(t, { ...how, answers: { ...answers, ...how.answers } });
  const frame = await mine.open("sheet.html");
  return {
    mine,
    frame,
    notes: frame.locator(".sticky"),
    boxes: frame.locator(".sticky textarea"),
    trouble: frame.getByRole("alert"),
    /** A tool of a note, which shows itself only to who points at it. */
    tool: (at: number, name: string) =>
      frame.locator(".sticky").nth(at).locator(`.tools [aria-label="${name}"]`),
    changed: (over: { writable?: boolean } = {}) =>
      mine.ask(frame, "sheet.changed", {
        doc: SHOWN,
        title: "Ideas",
        pageOfTitle: null,
        today: "2026-12-22",
        writable: true,
        ...over,
      }),
  };
}

type Mine = Awaited<ReturnType<typeof tisty>>;
export const asked = (mine: Mine, method: string) =>
  mine.calls.filter((one) => one.method === method);
export const args = (mine: Mine, method: string) => asked(mine, method).map((one) => one.args);

/** What a page asks of Tisty comes a moment after what set it off: it is looked at again until it is so. */
export async function eventually(isSo: () => boolean | Promise<boolean>, what: string) {
  const until = Date.now() + 5_000;
  while (!(await isSo()) && Date.now() < until) await nap(20);
  assert.ok(await isSo(), what);
}

export const nap = (ms = 300) => new Promise<void>((done) => setTimeout(done, ms));

export const wordsOf = (frame: Frame) =>
  frame
    .locator(".wall .words")
    .evaluateAll((all) =>
      all.map((one) => (one as HTMLTextAreaElement).value ?? one.textContent ?? ""),
    );

export async function reads(frame: Frame, expected: readonly string[]) {
  const joined = JSON.stringify(expected);
  await eventually(async () => JSON.stringify(await wordsOf(frame)) === joined, joined);
  assert.deepEqual(await wordsOf(frame), expected);
}

export const focused = (one: Locator) => one.evaluate((found) => found === document.activeElement);

/** Stops the clock of a page already open, so that its pauses pass only when the test says. */
export async function stopped(frame: Frame) {
  const { clock } = frame.page();
  await clock.install();
  await clock.pauseAt(Date.now() + 1_000);
  return clock;
}

export const roomy = (frame: Frame) =>
  frame.page().evaluate(() => {
    const held = document.querySelector("iframe");
    if (held) Object.assign(held.style, { width: "1000px", height: "700px" });
  });

/** A click on what is not the plugin, which takes the focus off its page. */
export const outside = (frame: Frame) => frame.page().mouse.click(900, 600);
