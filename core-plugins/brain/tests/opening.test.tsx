import { act } from "react";
import type { Root } from "react-dom/client";
import type { Look } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { networkOf } from "./shapes";

const bridge = vi.hoisted(() => ({
  hello: vi.fn(),
  onLook: vi.fn(),
  call: vi.fn(),
  copy: vi.fn(),
  ask: vi.fn(),
}));
vi.mock("../src/bridge", () => bridge);

const roots = vi.hoisted(() => [] as Root[]);
vi.mock("react-dom/client", async (real) => {
  const client = await real<typeof import("react-dom/client")>();
  return {
    ...client,
    createRoot: (...asked: Parameters<typeof client.createRoot>) => {
      const root = client.createRoot(...asked);
      roots.push(root);
      return root;
    },
  };
});

const seen = vi.hoisted(() => ({
  order: [] as string[],
  placed: [] as { x: Float32Array; y: Float32Array }[],
  nodes: [] as unknown[],
  hidden: [] as boolean[][],
  workers: [] as { onmessage: ((heard: { data: unknown }) => void) | null }[],
}));

vi.mock("../src/ui/brainsty/drawing", () => ({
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

import { start } from "../src/main";
import { type Asked, edgesOf, seeded, settle, weightsOf } from "../src/ui/brainsty/settling";
import { brainShaped } from "../src/ui/brainsty/shape";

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

const closed = async () => {
  Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true });
  await act(async () => {
    for (const root of roots.splice(0)) root.unmount();
  });
};

beforeEach(() => {
  Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: false });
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
    await start(into);
    await vi.waitFor(() => expect(seen.order).toContain("links.getNetwork"));
    expect(seen.order).toContain("store.list");
    await act(async () => new Promise((done) => setTimeout(done, 50)));
    expect(seen.order).not.toContain("canvas built");

    choices(["tisty.brainstySpin"]);

    await vi.waitFor(() => expect(seen.order).toContain("canvas built"));
    expect(seen.order.indexOf("store.get")).toBeLessThan(seen.order.indexOf("canvas built"));
  });

  it("has its worker up before Tisty greets it, and busy before the canvas is built", async () => {
    choices([]);
    await start(into);
    await vi.waitFor(() => expect(seen.order).toContain("canvas built"));

    const told = ["worker up", "greeted", "links.getNetwork", "nodes handed over", "canvas built"];
    // Strict mode runs an effect twice in a test, so only the first time of each counts.
    expect([...new Set(seen.order)].filter((one) => told.includes(one))).toEqual(told);
  });

  it("ends with every node where the layout alone puts it, shown as Tisty told it", async () => {
    const told: { x: Float32Array; y: Float32Array }[] = [];
    const { nodes, edges } = network;
    settle({ ...seeded(nodes), edges: edgesOf(edges), weights: weightsOf(edges) }, (step) =>
      told.push(step),
    );
    const last = brainShaped(told[told.length - 1]);

    choices([]);
    await start(into);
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
    await start(into);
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
