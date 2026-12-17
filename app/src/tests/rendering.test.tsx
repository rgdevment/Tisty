import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { Profiler, type ProfilerOnRenderCallback } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import type { Snapshot, Task } from "../core";

Object.defineProperty(window, "innerWidth", { configurable: true, value: 1440 });

const ipc = vi.hoisted(() => ({
  answer: (_cmd: string, _args: Record<string, unknown>): Promise<unknown> => Promise.resolve(null),
  asked: [] as string[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.asked.push(cmd);
    return ipc.answer(cmd, args ?? {});
  },
}));

const bus = vi.hoisted(() => ({
  heard: new Map<string, ((said: { payload: unknown }) => void)[]>(),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: (named: string, fn: (said: { payload: unknown }) => void) => {
    bus.heard.set(named, [...(bus.heard.get(named) ?? []), fn]);
    return Promise.resolve(() => {});
  },
  emit: () => Promise.resolve(),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: () => Promise.resolve(null),
  save: () => Promise.resolve(null),
  ask: () => Promise.resolve(true),
}));

vi.mock("@tauri-apps/api/webview", () => ({
  getCurrentWebview: () => ({ onDragDropEvent: () => Promise.resolve(() => {}) }),
}));

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    minimize: () => Promise.resolve(),
    toggleMaximize: () => Promise.resolve(),
    close: () => Promise.resolve(),
  }),
}));

// The list is counted from outside, so the same count reads the same before and after its insides change.
const lists = vi.hoisted(() => ({ drawn: 0 }));
vi.mock("../ui/TaskList", async (actual) => {
  const real = (await actual<typeof import("../ui/TaskList")>()).default;
  return {
    default: (props: Parameters<typeof real>[0]) => {
      lists.drawn += 1;
      return real(props);
    },
  };
});

const many = (count: number): Task[] =>
  Array.from({ length: count }, (_, at) => ({
    id: `T${String(at).padStart(5, "0")}`,
    title: `task number ${at}`,
    status: "open",
    priority: at % 7 === 0 ? "do" : "unset",
    order: `a${String(at).padStart(5, "0")}`,
    list: at % 5 === 0 ? "L1" : undefined,
    tags: at % 11 === 0 ? ["home"] : [],
    date:
      at % 13 === 0
        ? { at: `2026-06-${10 + (at % 9)}T09:00:00Z`, tz: "UTC", floating: true, has_time: false }
        : undefined,
    steps: [],
    log: [],
    volume: at % 3 === 0 ? { steps: 3, steps_done: 1, journal: 2 } : {},
  }));

let tasks: Task[];

const shot = (): Snapshot => ({
  tasks: tasks.filter((one) => one.status === "open"),
  total: tasks.filter((one) => one.status === "open").length,
  soonest: {},
  ahead: [],
  routines: [],
  lists: [{ id: "L1", name: "errands", order: "a0" } as Snapshot["lists"][number]],
  tags: [{ tag: "home", tasks: 1, docs: 0 }],
  counts: {},
  locale: "en",
  agents: {},
});

const seed = (count: number) => {
  tasks = many(count);
  ipc.asked = [];
  ipc.answer = (cmd, args) => {
    const held = tasks.find((one) => one.id === args.id);
    switch (cmd) {
      case "settle_in":
        return Promise.resolve({ ran: false, brought: false, agrees: true });
      case "docs":
        return Promise.resolve({ folders: [], docs: [] });
      case "sync_state":
        return Promise.resolve({ asked: true });
      case "snapshot":
        return Promise.resolve(structuredClone(shot()));
      case "owed":
      case "docs_with_task":
      case "let_go":
        return Promise.resolve([]);
      case "complete":
        if (held) held.status = "done";
        return Promise.resolve(structuredClone(held));
      default:
        return Promise.resolve(held ? structuredClone(held) : null);
    }
  };
};

interface Tally {
  commits: number;
  ms: number;
  lists: number;
}

const measured = () => {
  const tally: Tally = { commits: 0, ms: 0, lists: 0 };
  const onRender: ProfilerOnRenderCallback = (_id, _phase, actual) => {
    tally.commits += 1;
    tally.ms += actual;
  };
  const reset = () => {
    tally.commits = 0;
    tally.ms = 0;
    lists.drawn = 0;
  };
  const read = (): Tally => ({ ...tally, ms: Math.round(tally.ms), lists: lists.drawn });
  return { onRender, reset, read };
};

// The middle of the rounds, so one slow garbage collection does not speak for the rest.
const middle = (all: Tally[]) => {
  const ms = all.map((one) => one.ms).sort((a, b) => a - b);
  return { ...all[0], ms: ms[Math.floor(ms.length / 2)], each: all.map((one) => one.ms) };
};

const quiet = async () => {
  for (let round = 0; round < 5; round += 1) {
    await act(async () => {
      vi.advanceTimersByTime(50);
      await Promise.resolve();
    });
  }
};

const opened = async (count: number) => {
  seed(count);
  const meter = measured();
  render(
    <Profiler id="window" onRender={meter.onRender}>
      <App />
    </Profiler>,
  );
  await screen.findByText("task number 1", undefined, { timeout: 20000 });
  await quiet();
  return meter;
};

const ticked = async (meter: ReturnType<typeof measured>, at: number) => {
  meter.reset();
  const before = ipc.asked.filter((one) => one === "snapshot").length;
  fireEvent.click(screen.getByRole("button", { name: `Complete task number ${at}` }));
  await waitFor(() =>
    expect(ipc.asked.filter((one) => one === "snapshot").length).toBeGreaterThan(before),
  );
  await waitFor(() => expect(screen.queryByText(`task number ${at}`)).toBeNull());
  await quiet();
  return meter.read();
};

const refreshed = async (meter: ReturnType<typeof measured>, at: number) => {
  meter.reset();
  tasks[at].title = `renamed ${at}`;
  act(() => {
    for (const fn of bus.heard.get("captured") ?? []) fn({ payload: null });
  });
  await screen.findByText(`renamed ${at}`);
  await quiet();
  return meter.read();
};

const walked = async (meter: ReturnType<typeof measured>, at: number) => {
  const first = screen.getByText(`task number ${at}`).closest<HTMLElement>("[data-row]");
  if (!first) throw new Error("no row");
  act(() => first.focus());
  await quiet();
  meter.reset();
  fireEvent.keyDown(first, { key: "ArrowDown" });
  await quiet();
  return meter.read();
};

describe("what one change costs the window", () => {
  beforeEach(() => {
    bus.heard.clear();
    localStorage.clear();
  });

  // Run with TISTY_MEASURE=1 for the numbers on a thousand tasks; the suite keeps to a small list.
  it.runIf(process.env.TISTY_MEASURE)(
    "prints the cost of a tick, a refresh and a step of the focus with a thousand tasks",
    async () => {
      const meter = await opened(1000);
      const rounds = [21, 22, 23, 24, 25];
      const tick: Tally[] = [];
      const refresh: Tally[] = [];
      const step: Tally[] = [];
      for (const at of rounds) tick.push(await ticked(meter, at));
      for (const at of rounds) refresh.push(await refreshed(meter, at + 10));
      for (const at of rounds) step.push(await walked(meter, at + 20));
      // biome-ignore lint/suspicious/noConsole: the numbers are what this run is for.
      console.log(
        JSON.stringify({ tick: middle(tick), refresh: middle(refresh), step: middle(step) }),
      );
    },
    120000,
  );
});
