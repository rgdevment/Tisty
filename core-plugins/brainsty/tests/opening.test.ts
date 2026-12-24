import type { Look } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { act } from "./act.ts";
import { networkOf } from "./shapes.ts";

const bridge = vi.hoisted(() => ({ hello: vi.fn(), onAsked: vi.fn(), call: vi.fn() }));
vi.mock("../sdk/bridge.ts", () => ({
  get hello() {
    return bridge.hello();
  },
  onAsked: bridge.onAsked,
  call: bridge.call,
  saidOf: () => undefined,
}));

const seen = vi.hoisted(() => ({
  order: [] as string[],
  placed: [] as { x: Float32Array; y: Float32Array }[],
  nodes: [] as unknown[],
  hidden: [] as boolean[][],
  workers: [] as { onmessage: ((heard: { data: unknown }) => void) | null }[],
}));

vi.mock("../src/ui/graph/drawing.ts", () => ({
  drawNetwork: (_: unknown, network: { nodes: unknown[] }) => {
    seen.order.push("canvas built");
    seen.nodes = network.nodes;
    return {
      place: (spots: { x: Float32Array; y: Float32Array }) => seen.placed.push(spots),
      hide: (hidden: boolean[]) => seen.hidden.push(hidden),
      zoom: () => 0,
      toScreen: (point: [number, number]) => point,
      toGraph: (point: [number, number]) => point,
      nodeOnScreen: () => undefined,
      onFrame: () => () => {},
      beforeFrame: () => () => {},
      retheme: () => {},
      light: () => {},
      beside: () => [],
      heed: () => () => {},
      focus: () => {},
      turn: () => {},
      turned: () => false,
      kill: () => {},
    };
  },
}));

import { type Asked, edgesOf, seeded, settle, weightsOf } from "../src/core/settling.ts";
import { brainShaped } from "../src/core/shape.ts";
import { start } from "../src/view.ts";

const network = networkOf({
  nodes: Array.from({ length: 60 }, (_, n) => ({
    id: `n${n}`,
    kind: n < 6 ? "tag" : "task",
    title: `Node ${n}`,
    group: n < 6 ? null : `g${n % 5}`,
    state: n < 6 ? null : n % 3 === 0 ? "done" : "open",
  })),
  edges: Array.from({ length: 90 }, (_, n) => [6 + (n % 54), n % 6, n % 5] as const),
  near: 7,
});

let choices: (items: string[]) => void;
let into: HTMLElement;

const opened: { close(): void }[] = [];
const started = async () => opened.push(await start(into));
const closed = async () => {
  for (const one of opened.splice(0)) one.close();
};

beforeEach(() => {
  seen.order = [];
  seen.placed = [];
  seen.hidden = [];
  seen.workers = [];
  bridge.call.mockReset();
  const listed = new Promise<{ items: string[]; next: null }>((done) => {
    choices = (items) => done({ items, next: null });
  });
  bridge.hello.mockImplementation(async () => {
    seen.order.push("greeted");
    return { look: { theme: {}, dark: false, language: "en" } as unknown as Look, near: undefined };
  });
  bridge.call.mockImplementation(async (method: string) => {
    seen.order.push(method);
    if (method === "links.getNetwork") return network;
    if (method === "store.list") return listed;
    return method === "store.get" ? { value: "off" } : null;
  });
  // As the browser does: what is sent is copied, its answers wait for the page to be free, and none comes once ended.
  vi.stubGlobal(
    "Worker",
    class {
      onmessage: ((heard: { data: unknown }) => void) | null = null;
      ended = false;
      terminate = () => {
        this.ended = true;
      };
      addEventListener = () => undefined;
      constructor() {
        seen.order.push("worker up");
        seen.workers.push(this);
      }
      postMessage(asked: Asked, transfer: ArrayBuffer[]) {
        seen.order.push("nodes handed over");
        const its = structuredClone(asked, { transfer });
        setTimeout(() => {
          if (this.ended) return;
          settle(its, (data) => {
            if (!this.ended) this.onmessage?.({ data: structuredClone(data) });
          });
        });
      }
    },
  );
  into = document.createElement("div");
  document.body.append(into);
});

afterEach(async () => {
  await closed();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  document.body.replaceChildren();
});

describe("the brain as it opens", () => {
  it("asks for the network beside what the person left chosen, and draws once it has both", async () => {
    await started();
    await vi.waitFor(() => expect(seen.order).toContain("links.getNetwork"));
    expect(seen.order).toContain("store.list");
    await act(() => new Promise((done) => setTimeout(done, 50)));
    expect(seen.order).not.toContain("canvas built");

    choices(["tisty.brainstySpin"]);

    await vi.waitFor(() => expect(seen.order).toContain("canvas built"));
    expect(seen.order.indexOf("store.get")).toBeLessThan(seen.order.indexOf("canvas built"));
  });

  it("has its worker up before Tisty greets it, and busy before the canvas is built", async () => {
    choices([]);
    await started();
    await vi.waitFor(() => expect(seen.order).toContain("canvas built"));

    const told = ["worker up", "greeted", "links.getNetwork", "nodes handed over", "canvas built"];
    expect(seen.order.filter((one) => told.includes(one))).toEqual(told);
  });

  it("ends with every node where the layout alone puts it, shown as Tisty told it", async () => {
    const told: { x: Float32Array; y: Float32Array }[] = [];
    const { nodes, edges } = network;
    settle({ ...seeded(nodes), edges: edgesOf(edges), weights: weightsOf(edges) }, (step) =>
      told.push(step),
    );
    const last = brainShaped(told[told.length - 1]);

    choices([]);
    await started();
    await vi.waitFor(() => {
      expect(into.querySelector<HTMLElement>("figure")?.dataset.iterations).toBeDefined();
      expect(seen.hidden).not.toEqual([]);
    });

    const drawn = seen.placed[seen.placed.length - 1];
    expect([...drawn.x]).toEqual([...last.x]);
    expect([...drawn.y]).toEqual([...last.y]);
    expect(seen.nodes).toEqual(network.nodes);
    expect(seen.hidden.at(-1)).toEqual(nodes.map(() => false));
  });

  it("neither draws nor moves again for a step that comes once it is closed", async () => {
    choices([]);
    await started();
    await vi.waitFor(() => expect(seen.order).toContain("canvas built"));
    await closed();
    const placed = seen.placed.length;
    const framed = vi.spyOn(globalThis, "requestAnimationFrame");

    const { x, y } = seeded(network.nodes);
    for (const done of [false, true])
      for (const worker of seen.workers)
        worker.onmessage?.({ data: { x, y, done, iterations: 1, ms: 1 } });

    expect(seen.workers).not.toEqual([]);
    expect(framed).not.toHaveBeenCalled();
    expect(seen.placed).toHaveLength(placed);
  });
});
