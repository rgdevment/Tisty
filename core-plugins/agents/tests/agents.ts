import assert from "node:assert/strict";
import type { TestContext } from "node:test";
import type { Frame } from "playwright-core";
import type { AgentDoc, AgentLine, DocRead, HookLook, TistyMethods } from "tisty-api";
import { type Answers, type Mine, tisty } from "../sdk/simulated.mjs";
import { DOC, doc, hookLook } from "./samples.ts";

export * from "./samples.ts";

const WAIT_MS = 10_000;
const LOOK_AGAIN_MS = 20;
const QUIET_MS = 150;
const ROOM = { width: "720px", height: "2600px", border: "0" };
const WRITES: ReadonlySet<string> = new Set([
  "agents.addLead",
  "agents.copyRule",
  "agents.keep",
  "agents.moveSkill",
  "agents.runHook",
  "agents.setHere",
  "agents.setHook",
  "agents.setHookEntry",
]);

type Meters = TistyMethods["agents.getMeters"]["value"];
type Tried = TistyMethods["agents.runHook"]["value"];

/** What the simulated Tisty knows; a test changes it and tells the card again. */
export interface World {
  shown: AgentDoc | null;
  body: string;
  lines: readonly AgentLine[];
  more: boolean;
  hooked: HookLook;
  meters: Meters;
  answer: "done" | "declined";
  ran: Partial<Tried>;
}

export const worldOf = (over: Partial<World> = {}): World => ({
  shown: doc(),
  body: "---\nagent: global/rule/style.md\n---\nUse tabs\n",
  lines: [],
  more: false,
  hooked: hookLook(),
  meters: { hooks: [], skills: [], countsSkills: true },
  answer: "done",
  ran: {},
  ...over,
});

export const readOf = (text: string): DocRead => ({
  id: DOC,
  title: "Style",
  kind: "",
  pageOf: null,
  folder: null,
  language: null,
  tags: [],
  createdAt: null,
  changedAt: null,
  archived: false,
  flagged: false,
  locked: false,
  print: "p1",
  body: { text, cut: false },
  next: null,
  ideasFlagged: [],
});

export const answersOf = (world: World): Answers => {
  const done = () => ({ answer: world.answer });
  return {
    "agents.get": () => world.shown,
    "docs.get": () => readOf(world.body),
    "agents.getMeters": () => world.meters,
    "agents.getHook": () => world.hooked,
    "agents.getDiff": () => ({ items: [...world.lines], more: world.more }),
    "agents.getCopy": { body: { text: "the whole file", cut: false } },
    "agents.planSkill": ({ to }) => ({
      items: [{ folder: `{home}/${to}`, readers: ["Claude Code"], change: "add" }],
      next: null,
    }),
    "agents.keep": done,
    "agents.addLead": done,
    "agents.setHere": done,
    "agents.moveSkill": done,
    "agents.setHook": done,
    "agents.setHookEntry": done,
    "agents.copyRule": () => ({ answer: world.answer, id: "made" }),
    "agents.runHook": () => ({
      answer: world.answer,
      code: 0,
      error: { text: "", cut: false },
      timedOut: false,
      tookMs: 1,
      needs: null,
      ...world.ran,
    }),
  };
};

export const nap = (ms: number) => new Promise<void>((done) => setTimeout(done, ms));

/** What a page does comes a moment after what set it off: it is looked at again until it is so. */
export async function eventually(isSo: () => boolean | Promise<boolean>, what: string) {
  const until = Date.now() + WAIT_MS;
  while (!(await isSo()) && Date.now() < until) await nap(LOOK_AGAIN_MS);
  assert.ok(await isSo(), what);
}

export async function becomes<T>(read: () => T | Promise<T>, expected: T) {
  const until = Date.now() + WAIT_MS;
  const same = async () => JSON.stringify(await read()) === JSON.stringify(expected);
  while (!(await same()) && Date.now() < until) await nap(LOOK_AGAIN_MS);
  assert.deepStrictEqual(await read(), expected);
}

/** Waits until the plugin has stopped asking. */
export async function quiet(mine: Mine) {
  let before = -1;
  while (before !== mine.calls.length) {
    before = mine.calls.length;
    await nap(QUIET_MS);
  }
}

export const called = (mine: Mine, method: string) =>
  mine.calls.filter((one) => one.method === method);
export const sent = (mine: Mine, method: string) => called(mine, method).map((one) => one.args);
export const asked = (mine: Mine) =>
  mine.calls
    .filter((one) => WRITES.has(one.method))
    .map(({ method, args }) => ({ method, args: args as Record<string, unknown> }));

export const roomy = (frame: Frame) =>
  frame.page().evaluate((room) => {
    const held = document.querySelector("iframe");
    if (held) Object.assign(held.style, room);
  }, ROOM);

export const text = (frame: Frame) => frame.evaluate(() => document.body.textContent ?? "");
export const says = (frame: Frame, part: string) =>
  eventually(async () => (await text(frame)).includes(part), `it says ${part}`);

export const factOf = (frame: Frame, label: string) =>
  frame.evaluate(
    (wanted) =>
      [...document.querySelectorAll("dt")].find((one) => one.textContent === wanted)
        ?.nextElementSibling?.textContent ?? null,
    label,
  );

export const button = (frame: Frame, name: string) =>
  frame.getByRole("button", { name, exact: true, includeHidden: true });
export const offered = async (frame: Frame, name: string) =>
  (await button(frame, name).count()) > 0;
export const count = (frame: Frame, selector: string) => frame.locator(selector).count();
export const radio = (frame: Frame, label: string) =>
  frame.getByRole("radio", { name: new RegExp(`^${label}`) });
export const focused = (frame: Frame) =>
  frame.evaluate(() => document.activeElement?.textContent ?? null);

/** Puts these words where Tisty puts its own for a refusal, or takes them away. */
export const saying = (frame: Frame, said: string | null) =>
  frame.evaluate((words) => {
    const parse = JSON.parse;
    JSON.parse = (one: string) => {
      const read = parse(one);
      if (read?.error?.data) read.error.data.said = words ?? undefined;
      return read;
    };
  }, said);

export interface How {
  readonly answers?: Answers | ((world: World) => Answers);
  readonly without?: readonly string[];
  readonly language?: string;
  readonly locked?: boolean;
  readonly rowsAbove?: boolean;
}

/** A card of the plugin, open and read, with the hands a person has on it. */
export async function card(t: TestContext, over: Partial<World> = {}, how: How = {}) {
  const world = worldOf(over);
  const { language, without, locked = false, rowsAbove = false } = how;
  const mine = await tisty(t, {
    language,
    without,
    answers: {
      ...answersOf(world),
      ...(typeof how.answers === "function" ? how.answers(world) : how.answers),
    },
  });
  const open = async () => {
    const before = called(mine, "card.resize").length;
    const frame = await mine.open("card.html");
    await roomy(frame);
    await eventually(() => called(mine, "card.resize").length > before, "the card is drawn");
    await quiet(mine);
    return frame;
  };
  const tell = async (
    frame: Frame,
    changes: { doc?: string; locked?: boolean; rowsAbove?: boolean } = {},
  ) => {
    await mine.ask(frame, "card.changed", {
      doc: DOC,
      locked,
      editing: false,
      rowsAbove,
      ...changes,
    });
    await quiet(mine);
  };
  const frame = await open();
  if (locked || rowsAbove) await tell(frame);

  const press = async (name: string, at = 0, on = frame) => {
    await button(on, name).nth(at).click();
    await quiet(mine);
  };
  const shut = async () => {
    await frame.page().keyboard.press("Escape");
    await quiet(mine);
  };
  return {
    mine,
    frame,
    world,
    open,
    tell: (changes?: Parameters<typeof tell>[1], on = frame) => tell(on, changes),
    press,
    shut,
  };
}

/** A path as the card says it, with the slashes of the system the tests run on. */
export const onScreen = (path: string): string =>
  process.platform === "win32" ? path.replaceAll("/", "\\") : path;
