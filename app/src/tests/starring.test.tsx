import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import type { DoorDue, Snapshot, Task } from "../core";
import { dropLater } from "../dropLater";

Object.defineProperty(window, "innerWidth", { configurable: true, value: 1440 });

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  due: false,
  agents: null as DoorDue | null,
  answer: (_cmd: string, _args: Record<string, unknown>): Promise<unknown> => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    if (["plugins_open", "officials_went", "plugin_captures", "plugin_runs"].includes(cmd))
      return Promise.resolve([]);
    ipc.calls.push({ cmd, args: args ?? {} });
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

vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: () => Promise.resolve() }));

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

const bread: Task = {
  id: "01A",
  title: "buy bread",
  status: "open",
  priority: "unset",
  order: "a0",
  steps: [],
  log: [],
  volume: {},
};

let tasks: Task[];

const shot = (view: { archive?: boolean } | undefined): Snapshot => ({
  tasks: tasks.filter((one) => (view?.archive ? one.status !== "open" : one.status === "open")),
  total: tasks.filter((one) => (view?.archive ? one.status !== "open" : one.status === "open"))
    .length,
  soonest: {},
  ahead: [],
  routines: [],
  lists: [],
  tags: [],
  counts: {},
  locale: "en",
  agents: {},
});

beforeEach(() => {
  localStorage.clear();
  ipc.calls = [];
  ipc.due = false;
  ipc.agents = null;
  bus.heard.clear();
  tasks = structuredClone([bread]);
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
        return Promise.resolve(shot(args.view as { archive?: boolean } | undefined));
      case "owed":
        return Promise.resolve([]);
      case "star_due":
        return Promise.resolve(ipc.due);
      case "door_due":
        return Promise.resolve(ipc.agents);
      case "agent_turn":
        return Promise.resolve({ on: args.on });
      case "complete":
        if (held) held.status = "done";
        return Promise.resolve(held);
      default:
        return Promise.resolve(held);
    }
  };
});

const started = async () => {
  render(<App />);
  await screen.findByText("buy bread");
};

const complete = async () =>
  await userEvent.click(screen.getByRole("button", { name: /complete buy bread/i }));

const card = () => screen.queryByRole("status", { name: /support tisty/i });

const door = () => screen.queryByRole("status", { name: /your agents/i });

describe("when the card is allowed on screen", () => {
  it("stays away while the door is shut, and is asked about all the same", async () => {
    await started();
    await complete();

    await waitFor(() => expect(ipc.calls.some((one) => one.cmd === "star_due")).toBe(true));
    expect(card()).toBeNull();
  });

  it("arrives once the door is open, after a task is closed", async () => {
    ipc.due = true;
    await started();
    await complete();

    await waitFor(() => expect(card()).toBeTruthy());
  });

  it("asks nothing when nothing was closed", async () => {
    ipc.due = true;
    await started();

    expect(ipc.calls.some((one) => one.cmd === "star_due")).toBe(false);
    expect(card()).toBeNull();
  });
});

describe("what takes the card away without answering it", () => {
  it("goes when the window withdraws to the tray", async () => {
    ipc.due = true;
    await started();
    await complete();
    await waitFor(() => expect(card()).toBeTruthy());

    await act(async () => {
      for (const fn of bus.heard.get("withdrawn") ?? []) fn({ payload: null });
    });

    expect(card()).toBeNull();
    expect(ipc.calls.some((one) => one.cmd === "star_done")).toBe(false);
  });

  it("goes when the person moves to another screen", async () => {
    ipc.due = true;
    await started();
    await complete();
    await waitFor(() => expect(card()).toBeTruthy());

    await userEvent.click(screen.getByRole("button", { name: /^archive$/i }));

    await waitFor(() => expect(card()).toBeNull());
    expect(ipc.calls.some((one) => one.cmd === "star_done")).toBe(false);
  });
});

describe("the card that offers the assistant a door", () => {
  it("waits for nothing to be finished, unlike the star", async () => {
    ipc.agents = { why: "installed", by: null };
    await started();

    await waitFor(() => expect(door()).toBeTruthy());
  });

  it("stays away on a machine with no assistant on it", async () => {
    await started();

    await waitFor(() => expect(ipc.calls.some((one) => one.cmd === "door_due")).toBe(true));
    expect(door()).toBeNull();
  });

  it("goes first when the star falls due at the same moment", async () => {
    ipc.due = true;
    ipc.agents = { why: "installed", by: null };
    await started();
    await complete();

    await waitFor(() => expect(door()).toBeTruthy());
    expect(card()).toBeNull();
  });

  it("walks to the assistants, not to the settings at large", async () => {
    ipc.agents = { why: "installed", by: null };
    await started();
    await waitFor(() => expect(door()).toBeTruthy());

    await userEvent.click(screen.getByRole("button", { name: /open settings/i }));

    await waitFor(() => expect(screen.getByRole("tab", { name: /^agents$/i })).toBeTruthy());
    expect(screen.getByRole("tab", { name: /^agents$/i }).getAttribute("aria-selected")).toBe(
      "true",
    );
  });
});

describe("the card for an assistant turned away at the door", () => {
  it("arrives when the window comes back, without a restart", async () => {
    await started();
    await waitFor(() => expect(ipc.calls.some((one) => one.cmd === "door_due")).toBe(true));
    expect(door()).toBeNull();

    ipc.agents = { why: "knocked", by: "codex" };
    await act(async () => {
      window.dispatchEvent(new Event("focus"));
    });

    await waitFor(() => expect(screen.getByText(/codex tried to come in/i)).toBeTruthy());
  });

  it("does not bring back a card put off for now when the window comes back", async () => {
    ipc.agents = { why: "installed", by: null };
    await started();
    await waitFor(() => expect(door()).toBeTruthy());
    await userEvent.click(screen.getByRole("button", { name: /not now/i }));
    expect(door()).toBeNull();

    await act(async () => {
      window.dispatchEvent(new Event("focus"));
    });

    expect(door()).toBeNull();
  });

  it("lets it in from the card without leaving the screen", async () => {
    ipc.agents = { why: "knocked", by: "codex" };
    await started();
    await waitFor(() => expect(door()).toBeTruthy());

    await userEvent.click(screen.getByRole("button", { name: /let it in/i }));

    await waitFor(() => expect(screen.getByText(/codex can work with you now/i)).toBeTruthy());
    expect(ipc.calls.some((one) => one.cmd === "agent_turn" && one.args.on === true)).toBe(true);
    expect(screen.queryByRole("tab", { name: /^agents$/i })).toBeNull();
  });

  it("stays when the person moves to another screen", async () => {
    ipc.agents = { why: "knocked", by: null };
    await started();
    await waitFor(() => expect(door()).toBeTruthy());

    await userEvent.click(screen.getByRole("button", { name: /^archive$/i }));

    expect(door()).toBeTruthy();
    expect(screen.getByText("An agent tried to come in.")).toBeTruthy();
  });
});

describe("a delete still waiting when the window withdraws", () => {
  it("goes now, since nobody is left to undo it", async () => {
    await started();
    const run = vi.fn(() => Promise.resolve());
    dropLater({ hides: [], said: "x", run });

    await act(async () => {
      for (const fn of bus.heard.get("withdrawn") ?? []) fn({ payload: null });
    });

    await waitFor(() => expect(run).toHaveBeenCalledTimes(1));
  });
});
