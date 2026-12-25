import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import type { Seen } from "../api/plugins";
import type { Task } from "../core";
import { detailOf, type Hands } from "../detailing";
import { t } from "../locales";
import { setOpen, setRunner } from "../plugins/host";
import Detail from "../ui/Detail";
import Docs from "../ui/Docs";

const rust = vi.hoisted(() => ({
  asked: [] as unknown[],
  sees: (): Promise<unknown> => Promise.resolve(null),
}));

vi.mock("../desk", async (real) => ({
  ...(await real<typeof import("../desk")>()),
  useDesk: () => ({ papersChanged: () => {} }),
}));

vi.mock("@tauri-apps/api/core", async () => ({
  invoke: (await import("./opened")).opening((cmd: string, args?: Record<string, unknown>) => {
    if (cmd === "plugin_sees") {
      rust.asked.push([args?.at, args?.id]);
      return rust.sees();
    }
    if (cmd === "doc_read") return Promise.resolve("# Compras\n\nleche");
    if (cmd === "doc_backable") return Promise.resolve(false);
    if (cmd === "agent_hook_look_wsl") return Promise.resolve([]);
    return Promise.resolve(null);
  }),
}));

vi.mock("../ui/Sheet", () => ({
  default: ({ more }: { more?: React.ReactNode }) => <div data-testid="sheet">{more}</div>,
}));

const plugin: OpenPlugin = {
  id: "alpha",
  name: "Alpha",
  granted: ["ui.commands", "ui.bars"],
  contributes: {
    commands: [{ id: "run", title: "Run" }],
    views: [],
    bars: [
      { id: "send", title: "Send the document", where: "doc", command: "run" },
      { id: "time", title: "Time the task", where: "task", command: "run" },
    ],
    blocks: [],
  },
};

const seen = (by: Seen["by"]): Seen => ({ locked: false, archived: false, by });
const runner = vi.fn(() => Promise.resolve(null));
const failWith = vi.fn();

const DOC = {
  id: "01F",
  file: "a3f1-0001",
  title: "Compras",
  folder: null,
  archived: false,
  away: false,
};

const task = (id: string) =>
  ({
    id,
    title: `Task ${id}`,
    status: "open",
    priority: "do",
    order: "a0",
    steps: [],
    log: [],
    tags: [],
    reminders: [],
  }) as unknown as Task;

const hands = {
  data: { lists: [], tags: [], wholes: {} },
  wholes: {},
  paces: {},
  fail: vi.fn(),
  failWith,
} as unknown as Hands;

const detail = (id: string) => <Detail onCollapse={vi.fn()} {...detailOf(task(id), hands)} />;

const press = async (name: string) => {
  const button = await screen.findByRole("button", { name });
  await act(async () => {
    fireEvent.mouseDown(button);
  });
};

const rows = () => screen.getAllByRole("menuitem").map((one) => one.textContent);

beforeEach(() => {
  rust.asked.length = 0;
  rust.sees = () => Promise.resolve(seen({ alpha: "doc" }));
  runner.mockClear();
  setRunner(runner);
  setOpen([plugin]);
});

afterEach(() => {
  cleanup();
  setOpen(null);
  setRunner(null);
});

describe("the menu of an open document", () => {
  const shown = async () => {
    render(<Docs open={DOC.file} known={[DOC]} onKept={vi.fn()} onError={vi.fn()} />);
    await screen.findByTestId("sheet");
  };

  it("ends with what a plugin adds to a document, under its name, told its public id", async () => {
    await shown();
    await press(t("pageMore"));

    expect(rust.asked).toEqual([["doc", DOC.file]]);
    expect(rows().slice(-1)[0]).toContain("Send the document");
    expect(rows().join()).not.toContain("Time the task");
    const theirs = within(screen.getByRole("group", { name: "Alpha" }));
    fireEvent.click(theirs.getByRole("menuitem"));
    expect(runner).toHaveBeenCalledWith("alpha", { command: "run", doc: DOC.file });
  });

  it("leaves out a plugin that may not read it, and keeps Tisty's own", async () => {
    rust.sees = () => Promise.resolve(seen({}));
    await shown();
    await press(t("pageMore"));

    expect(rows().join()).toContain(t("viewMarkdown"));
    expect(screen.queryByRole("group", { name: "Alpha" })).toBeNull();
  });

  it("opens at once, asking Rust nothing, when no plugin adds to it", async () => {
    setOpen([]);
    await shown();
    await press(t("pageMore"));

    expect(rows().join()).toContain(t("viewMarkdown"));
    expect(rust.asked).toEqual([]);
  });

  it("closes with a second press and asks nothing again", async () => {
    await shown();
    await press(t("pageMore"));
    await press(t("pageMore"));

    expect(screen.queryByRole("menu")).toBeNull();
    expect(rust.asked).toHaveLength(1);
  });
});

describe("the menu of an open task", () => {
  it("ends with what a plugin adds to a task, under its name", async () => {
    render(detail("01T"));
    await press(t("more"));

    expect(rust.asked).toEqual([["task", "01T"]]);
    expect(rows().slice(-1)[0]).toContain("Time the task");
    expect(rows().join()).toContain(t("copyLink"));
    fireEvent.click(within(screen.getByRole("group", { name: "Alpha" })).getByRole("menuitem"));
    expect(runner).toHaveBeenCalledWith("alpha", { command: "run", task: "01T" });
  });

  it("does not open over another task shown while it waited", async () => {
    let answer = (_now: Seen) => {};
    rust.sees = () => new Promise<Seen>((ready) => (answer = ready));
    const { rerender } = render(detail("01T"));
    await press(t("more"));
    rerender(detail("02T"));
    await act(async () => answer(seen({ alpha: null })));

    expect(screen.queryByRole("menu")).toBeNull();
  });
});
