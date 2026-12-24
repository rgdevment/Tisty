import assert from "node:assert/strict";
import { join } from "node:path";
import type { TestContext } from "node:test";
import type { Frame } from "playwright-core";
import { refuses, tisty } from "../sdk/simulated.mjs";
import words from "../src/words/studio/en.json" with { type: "json" };

export const SEQUENCE = "sequenceDiagram\n  A->>B: hola\n";
export const FLOW = "flowchart TD\n  A --> B\n";
export const THREE = "flowchart TD\n  A --> B\n  B --> C\n";
export const LENT = { "mermaid@12": join(import.meta.dirname, "mermaid", "library.js") };
export const TEXT = words.diagramDiagramText;

type How = NonNullable<Parameters<typeof tisty>[1]>;
type Mine = Awaited<ReturnType<typeof tisty>>;

export const asked = (mine: Mine, method: string) =>
  mine.calls.filter((one) => one.method === method);
export const argsOf = <T = Record<string, unknown>>(mine: Mine, method: string) =>
  asked(mine, method).map((one) => one.args as T);

/** What a page asks of Tisty comes a moment after what set it off: it is looked at again until it is so. */
export async function eventually(isSo: () => boolean | Promise<boolean>, what: string) {
  const until = Date.now() + 5_000;
  let so = await isSo();
  while (!so && Date.now() < until) {
    await new Promise((done) => setTimeout(done, 20));
    so = await isSo();
  }
  assert.ok(so, what);
}

/** Gives a page time to do what it must not: nothing tells when something will never come. */
export const quiet = (ms = 300) => new Promise((done) => setTimeout(done, ms));

export const held = <T>() => {
  const all: {
    answer(value: T): void;
    refuse(why: "failed" | "denied" | "changed" | "busy"): void;
  }[] = [];
  const answering = () => {
    const { promise, resolve, reject } = Promise.withResolvers<T>();
    all.push({
      answer: resolve,
      refuse(why) {
        try {
          refuses(why)();
        } catch (refusal) {
          reject(refusal);
        }
      },
    });
    return promise;
  };
  return { all, answering };
};

// A block hangs from a document, itself a frame: both take the size, or what is past the outer one cannot be pressed.
export async function resized(frame: Frame, width: number, height: number) {
  frame.page().setDefaultTimeout(8_000);
  const element = await frame.frameElement();
  await element.evaluate(
    (inner, [wide, tall]) => {
      const sized = (one: HTMLElement, more: number) => {
        one.style.width = `${wide + more}px`;
        one.style.height = `${tall + more}px`;
        one.style.border = "0";
      };
      sized(inner as HTMLElement, 0);
      const outer = (inner as HTMLElement).ownerDocument.defaultView?.frameElement;
      if (outer) sized(outer as HTMLElement, 40);
    },
    [width, height],
  );
}

export const lent = (frame: Frame) =>
  frame.evaluate(() =>
    (
      (Reflect.get(globalThis, "lent")?.calls ?? []) as {
        name: string;
        source: string;
        settings: Record<string, unknown>;
      }[]
    ).slice(),
  );

export const release = (frame: Frame, at: number) =>
  frame.evaluate((index) => Reflect.get(globalThis, "lent").held[index](), at);

export const waiting = (frame: Frame) =>
  frame.evaluate(() => (Reflect.get(globalThis, "lent")?.held.length ?? 0) as number);

export function partsOfBlock(frame: Frame) {
  const sheet = frame.locator(".diagram-sheet");
  return {
    frame,
    sheet,
    figure: frame.locator("figure.diagram"),
    code: frame.locator(".diagram-sheet > pre > code"),
    exporting: frame.locator(".diagram-bar > button").first(),
    buttons: frame.locator(".diagram-bar > button"),
    said: frame.locator(".diagram-bar output"),
    menu: frame.getByRole("menu"),
    rows: frame.getByRole("menuitem"),
    words: () => frame.locator(".diagram-sheet svg desc").textContent(),
    drawn: () => sheet.locator("svg, pre").first().waitFor(),
    drawnClass: async () =>
      ((await frame.locator("figure.diagram").getAttribute("class")) ?? "").includes("drawn"),
  };
}

export async function block(
  t: TestContext,
  { source = FLOW, opens = true, ...how }: How & { source?: string; opens?: boolean } = {},
) {
  const mine = await tisty(t, {
    uses: LENT,
    ...how,
    answers: { "block.get": { source, opens, language: "mermaid" }, ...how.answers },
  });
  const frame = await mine.open("block.html");
  await resized(frame, 640, 420);
  const parts = partsOfBlock(frame);
  return { mine, ...parts };
}

export async function drawnBlock(t: TestContext, how: Parameters<typeof block>[1] = {}) {
  const page = await block(t, how);
  await page.drawn();
  await eventually(() => asked(page.mine, "block.setDrawing").length > 0, "no picture was told");
  return page;
}

export interface Item {
  readonly id: string;
  readonly active?: boolean;
  readonly disabled?: boolean;
}

export async function diagramWindow(
  t: TestContext,
  { source = SEQUENCE, asks = false, ...how }: How & { source?: string; asks?: boolean } = {},
) {
  const mine = await tisty(t, {
    uses: LENT,
    ...how,
    answers: { "block.get": { source, asks, opens: false, language: "mermaid" }, ...how.answers },
  });
  const frame = await mine.open("window.html");
  await resized(frame, 1000, 700);
  const text = frame.getByLabel(TEXT, { exact: true });
  await text.waitFor();
  await frame.evaluate(() => {
    Object.defineProperty(navigator, "userAgent", { configurable: true, get: () => "Windows" });
  });
  const items = () => argsOf<{ items: Item[] }>(mine, "ui.setItems").at(-1)?.items ?? [];
  const holds = () => argsOf<{ source: string | null }>(mine, "block.hold").at(-1)?.source;
  const nothingToSave = () => items().find((one) => one.id === "save")?.disabled;
  await eventually(() => items().length > 0 && holds() !== undefined, "the window told nothing");
  return {
    mine,
    frame,
    text,
    items,
    holds,
    nothingToSave,
    alert: frame.getByRole("alert"),
    button: (name: string) => frame.getByRole("button", { name, exact: true }),
    menu: frame.getByRole("menu"),
    rows: frame.getByRole("menuitem"),
    row: (name: string) => frame.getByRole("menuitem", { name, exact: true }),
    save: () => mine.ask(frame, "command.run", { command: "save" }),
    // It is answered once the menu closes.
    exporting: async (left = 40) => {
      const closed: unknown[] = [];
      const answer = mine
        .ask(frame, "command.run", { command: "export", left })
        .then((said) => void closed.push(said.value))
        .catch(() => undefined);
      await frame.getByRole("menu").waitFor();
      return { closed, answer };
    },
    writes: () => argsOf<{ source: string }>(mine, "block.update"),
    proposals: () => argsOf<{ source: string }>(mine, "block.propose"),
    says: (words: string | null) =>
      eventually(() => holds() === words, `it holds ${String(holds())}`),
    saveable: (yes: boolean) =>
      eventually(() => nothingToSave() === !yes, `Save is ${yes ? "off" : "on"}`),
  };
}
