import assert from "node:assert/strict";
import type { TestContext } from "node:test";
import type { Frame } from "playwright-core";
import type { FileFacts, LinkCard, Network, Node } from "tisty-api";
import { type Answers, type Mine, tisty } from "../sdk/simulated.mjs";
import { en } from "../src/words/en.ts";

const node = (id: string, kind: Node["kind"], title: string, more: Partial<Node> = {}): Node => ({
  id,
  kind,
  title,
  group: null,
  state: kind === "tag" || kind === "file" ? null : "open",
  day: null,
  ...more,
});

export const MAP = "attachments/map-1a2b3c4d.png";

/** A trip, with what is written of it, its files and what an agent left beside. */
export const TRIP: Network = {
  nodes: [
    node("notes.md", "doc", "Notes", { group: "trip" }),
    node("01A", "task", "Buy bread", { group: "home" }),
    node("#food", "tag", "food"),
    node(MAP, "file", "map-1a2b3c4d.png"),
    node("plans.md", "page", "Plans", { group: "trip", state: "archived" }),
    node("01B", "task", "Buy milk", { group: "home", state: "done" }),
    node("AGENTS.md", "doc", "Rules", { group: "agents" }),
    ...Array.from({ length: 40 }, (_, at) => node(`far-${at}`, "task", `Far ${at}`)),
  ],
  edges: [
    [0, 1, 0],
    [1, 2, 3],
    [0, 3, 4],
    [4, 0, 2],
    [5, 2, 3],
    [6, 0, 1],
    ...Array.from({ length: 40 }, (_, at) => [7 + at, at % 7, at % 5] as const),
  ],
  near: null,
  leftOut: { nodes: 1200, edges: 34 },
  guessed: [
    { from: 1, to: 5, score: 0.9, shared: ["buy", "food"] },
    { from: 4, to: 1, score: 0.6, shared: ["trip"] },
  ],
  groups: [
    { id: "trip", name: "The trip", color: "teal", agents: false },
    { id: "home", name: "Home", color: "orange", agents: false },
    { id: "agents", name: "AGENTS", color: "coral", agents: true },
  ],
};

const near = (id: string, kind: LinkCard["kind"], title: string) => ({
  id,
  kind,
  title,
  state: "open" as const,
});

export const NOTES = {
  id: "notes.md",
  kind: "doc",
  title: "Notes",
  state: "open",
  address: "tisty://doc/notes",
  bytes: 2400,
  words: 380,
  language: "en",
  createdAt: "2026-11-02T15:00:00Z",
  changedAt: "2026-11-18T15:00:00Z",
  pageOf: null,
  tags: ["food"],
  citedBy: [near("01A", "task", "Buy bread")],
  mentionedBy: Array.from({ length: 7 }, (_, at) => near(`gone-${at}`, "doc", `Gone ${at}`)),
} as unknown as LinkCard;

export const BREAD = {
  ...NOTES,
  id: "01A",
  kind: "task",
  title: "Buy bread",
  address: "tisty://task?id=01A",
  standing: "late",
  day: "2026-11-18",
  deadline: "2026-11-20",
  steps: { done: 2, total: 5, saidDone: 1 },
  source: "a letter",
  partOf: near("01Z", "task", "The party"),
  parts: [near("01Y", "task", "The cake")],
  tags: [],
  citedBy: [],
  mentionedBy: [],
} as unknown as LinkCard;

const FACTS: FileFacts = { bytes: 24_000, changedAt: "2026-11-18T15:00:00Z" } as FileFacts;
const DOT =
  "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

export interface Opened {
  readonly mine: Mine;
  readonly frame: Frame;
  readonly finder: ReturnType<Frame["locator"]>;
  readonly card: ReturnType<Frame["locator"]>;
  readonly graph: ReturnType<Frame["locator"]>;
  /** Presses a button by the word it says or carries. */
  press(name: string, within?: string): Promise<void>;
  /** Looks for a node by its name and goes to it. */
  find(name: string): Promise<void>;
}

/** Opens the view on a Tisty that keeps the trip, and what the person left chosen. */
export async function opened(
  t: TestContext,
  how: { without?: string[]; answers?: Answers; left?: Record<string, string> } = {},
): Promise<Opened> {
  const left = new Map(Object.entries(how.left ?? {}));
  const mine = await tisty(t, {
    without: how.without ?? [],
    answers: {
      "links.getNetwork": TRIP,
      "links.getCard": ({ id }) => ({ "notes.md": NOTES, "01A": BREAD })[id] ?? null,
      "links.getFile": FACTS,
      "links.getPreview": { image: DOT },
      "store.list": () => ({ items: [...left.keys()], next: null }),
      "store.get": ({ key }) => ({ value: left.get(key) ?? null }),
      "store.set": ({ key, value }) => {
        left.set(key, String(value));
        return null;
      },
      "store.delete": ({ key }) => ({ deleted: left.delete(key) }),
      ...how.answers,
    },
  });
  const frame = await mine.open("view.html");
  // As wide as Tisty gives a view, where the panels do not lie over each other.
  await frame.parentFrame()?.evaluate(() => {
    const held = document.querySelector("iframe");
    if (held) Object.assign(held.style, { border: "0", width: "100vw", height: "95vh" });
  });
  const finder = frame.locator('input[type="search"]');
  const card = frame.locator("aside");
  return {
    mine,
    frame,
    finder,
    card,
    graph: frame.locator("figure"),
    press: (name, within = "body") =>
      frame.locator(within).getByRole("button", { name, exact: true }).click(),
    async find(name) {
      await finder.fill(name);
      await finder.press("Enter");
      await card.waitFor();
    },
  };
}

/** Waits until the network stops moving, which the view says on its canvas. */
export const settled = ({ frame }: Opened): Promise<void> =>
  frame.locator("figure[data-iterations]").waitFor();

export const asked = (mine: Mine, method: string) =>
  mine.calls.filter((one) => one.method === method);

export async function eventually(is: () => boolean | Promise<boolean>, what: string) {
  for (let left = 100; left > 0; left -= 1) {
    if (await is()) return;
    await new Promise((done) => setTimeout(done, 50));
  }
  assert.fail(`it never came to be that ${what}`);
}

export const words = en;
export const filled = (text: string, name: string, other = ""): string =>
  text.replace("{{name}}", name).replace("{{other}}", other);
