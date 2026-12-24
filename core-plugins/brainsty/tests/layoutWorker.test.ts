import { readFileSync } from "node:fs";
import { join } from "node:path";
import { createContext, Script } from "node:vm";
import { parseAst } from "vite";
import { describe, expect, it } from "vitest";
import type { Neuron } from "../src/core/network.ts";
import { edgesOf, type Step, seeded } from "../src/core/settling.ts";

const VIEW = readFileSync(join(import.meta.dirname, "../package/view.js"), "utf8");

type Node = { type?: string; [field: string]: unknown };

const each = (node: unknown, seen: (node: Node) => void) => {
  if (Array.isArray(node)) for (const one of node) each(one, seen);
  else if (node && typeof node === "object") {
    if (typeof (node as Node).type === "string") seen(node as Node);
    for (const one of Object.values(node)) each(one, seen);
  }
};

const textOf = (node: Node): string | null => {
  if (node.type === "Literal" && typeof node.value === "string") return node.value;
  if (node.type !== "TemplateLiteral" || (node.expressions as unknown[]).length > 0) return null;
  return (node.quasis as { value: { cooked: string } }[])[0]?.value.cooked ?? null;
};

const texts: string[] = [];
const workersAskedAs: unknown[] = [];
each(parseAst(VIEW), (node) => {
  const text = textOf(node);
  if (text?.includes("self.onmessage")) texts.push(text);
  if (node.type !== "NewExpression" || (node.callee as Node).name !== "Worker") return;
  const [, options] = node.arguments as Node[];
  const type = (options?.properties as Node[] | undefined)?.find(
    (one) => (one.key as Node | undefined)?.name === "type",
  );
  workersAskedAs.push(type ? textOf(type.value as Node) : "classic");
});

const nodes: Neuron[] = Array.from({ length: 30 }, (_, at) => ({
  id: `task-${at}`,
  kind: "task",
  title: `Task ${at}`,
  group: at % 2 ? "home" : "work",
}));
const edges = nodes.slice(1).map((_, at) => [at % 3, at + 1, 0] as const);

// Only what a worker started from a blob has: no window and no document, and its code read as a script.
const inAWorker = (code: string) => {
  const posted: Step[] = [];
  const room: Record<string, unknown> = {
    performance,
    postMessage: (step: Step) => posted.push(step),
  };
  room.self = room;
  new Script(code).runInContext(createContext(room));
  return { posted, room };
};

describe("the layout worker the package carries", () => {
  it("is started as a classic script, the only kind the frame runs from a blob", () => {
    expect(texts).toHaveLength(1);
    expect(workersAskedAs.length).toBeGreaterThan(0);
    expect(new Set(workersAskedAs)).toEqual(new Set(["classic"]));
  });

  it("lays the network out with no window to lean on", () => {
    const { posted, room } = inAWorker(texts[0]);
    const spots = seeded(nodes);
    const started = [...spots.x];

    (room.onmessage as (asked: { data: unknown }) => void)({
      data: { x: spots.x, y: spots.y, edges: edgesOf(edges) },
    });

    const last = posted.at(-1);
    expect(last?.done).toBe(true);
    expect(last?.iterations).toBeGreaterThan(0);
    const settled = [...(last?.x ?? [])];
    expect(settled).toHaveLength(nodes.length);
    expect(settled.every(Number.isFinite)).toBe(true);
    expect(settled).not.toEqual(started);
  });
});
