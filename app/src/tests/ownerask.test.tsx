import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Task } from "../core";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));

const task = (id: string, more: Partial<Task> = {}): Task =>
  ({
    id,
    title: `task ${id}`,
    status: "open",
    priority: "unset",
    order: "a0",
    tags: [],
    reminders: [],
    log: [{ id: "n1", body: "- first line\nsecond line\nthird line" }],
    created_by: "me",
    ...more,
  }) as unknown as Task;

const said = (more: Record<string, unknown> = {}) => ({
  at: "2026-12-10T09:00:00Z",
  by: "dev_agent",
  entry: "n1",
  via: "claude-code",
  ...more,
});

const load = async () => {
  const who = await import("../who");
  const locales = await import("../locales");
  const ask = await import("../ui/OwnerAsk");
  const handed = await import("../ui/Handed");
  const list = await import("../ui/TaskList");
  who.knowAgents({ dev_agent: "canelo 39" }, { clients: { "claude-code": "Claude Code" } });
  return {
    OwnerAsk: ask.default,
    Handed: handed.default,
    TaskList: list.default,
    t: locales.t,
    fill: locales.fill,
  };
};

beforeEach(() => {
  vi.resetModules();
  localStorage.clear();
});

afterEach(() => localStorage.clear());

describe("an agent asking to take a task", () => {
  it("renders nothing when nothing was asked", async () => {
    const { OwnerAsk } = await load();
    const { container } = render(<OwnerAsk task={task("1")} onGive={vi.fn()} onKeep={vi.fn()} />);

    expect(container.firstChild).toBeNull();
  });

  it("renders nothing on a closed task, even with an ask on it", async () => {
    const { OwnerAsk } = await load();
    const { container } = render(
      <OwnerAsk
        task={task("1", { status: "done", owner_asked: said() })}
        onGive={vi.fn()}
        onKeep={vi.fn()}
      />,
    );

    expect(container.firstChild).toBeNull();
  });

  it("names the client and says why, and each button calls its own handler", async () => {
    const { OwnerAsk, fill } = await load();
    const onGive = vi.fn();
    const onKeep = vi.fn();
    const { container } = render(
      <OwnerAsk task={task("1", { owner_asked: said() })} onGive={onGive} onKeep={onKeep} />,
    );

    expect(container.querySelector("[data-owner-ask]")).toBeTruthy();
    expect(screen.getByText(new RegExp(fill("agentNamedAsksToTake", "Claude Code")))).toBeTruthy();
    expect(screen.getByText("first line")).toBeTruthy();
    expect(screen.getByText("second line")).toBeTruthy();
    expect(screen.queryByText("third line")).toBeNull();

    await userEvent.click(screen.getByRole("button", { name: /Let it do it/ }));
    expect(onGive).toHaveBeenCalledTimes(1);
    expect(onKeep).not.toHaveBeenCalled();

    await userEvent.click(screen.getByRole("button", { name: /Still mine/ }));
    expect(onKeep).toHaveBeenCalledTimes(1);
    expect(onGive).toHaveBeenCalledTimes(1);
  });

  it("does not name a client it does not know", async () => {
    const { OwnerAsk, t } = await load();
    render(
      <OwnerAsk
        task={task("1", { owner_asked: said({ via: undefined }) })}
        onGive={vi.fn()}
        onKeep={vi.fn()}
      />,
    );

    expect(screen.getByText(new RegExp(t("agentAsksToTake")))).toBeTruthy();
  });
});

describe("a task an agent handed over", () => {
  const handed = (more: Partial<Task> = {}) =>
    task("1", { owner: "person", handed: said() as unknown as Task["handed"], ...more });

  it("renders nothing when nothing was handed or the task is closed", async () => {
    const { Handed } = await load();
    const a = render(<Handed task={task("1")} onSeen={vi.fn()} onHandBack={vi.fn()} />);
    expect(a.container.firstChild).toBeNull();

    const b = render(
      <Handed task={handed({ status: "done" })} onSeen={vi.fn()} onHandBack={vi.fn()} />,
    );
    expect(b.container.firstChild).toBeNull();
  });

  it("says who handed it, the first line beside it, and calls the right handler", async () => {
    const { Handed, fill } = await load();
    const onSeen = vi.fn();
    const onHandBack = vi.fn();
    const { container } = render(
      <Handed task={handed()} onSeen={onSeen} onHandBack={onHandBack} />,
    );

    expect(container.querySelector("[data-handed]")).toBeTruthy();
    expect(screen.getByText(new RegExp(fill("agentNamedHandedYou", "Claude Code")))).toBeTruthy();
    expect(screen.getByText(/first line/)).toBeTruthy();
    expect(screen.getByText("second line")).toBeTruthy();

    await userEvent.click(screen.getByRole("button", { name: /Got it/ }));
    expect(onSeen).toHaveBeenCalledTimes(1);
    expect(onHandBack).not.toHaveBeenCalled();

    await userEvent.click(screen.getByRole("button", { name: /Hand back/ }));
    expect(onHandBack).toHaveBeenCalledTimes(1);
    expect(onSeen).toHaveBeenCalledTimes(1);
  });
});

describe("the tray's confirm-all", () => {
  const byAgent = (id: string, more: Partial<Task> = {}) =>
    task(id, { created_by: "dev_agent", created_via: "claude-code", ...more });
  const ready = (id: string, more: Partial<Task> = {}) =>
    byAgent(id, { resolved: said(), ...more });
  const weekly = { each: { every: 1, unit: "week" } } as unknown as Task["repeat"];

  const show = (
    all: Awaited<ReturnType<typeof load>>,
    tasks: Task[],
    props: Partial<React.ComponentProps<typeof all.TaskList>>,
  ) =>
    render(<all.TaskList tasks={tasks} lists={[]} title="Open" onSelect={() => {}} {...props} />);

  it("takes the said-not-doing tasks and leaves the routines, only in the said slice", async () => {
    const all = await load();
    const onConfirmAll = vi.fn();
    const ones = [ready("a1"), ready("a2", { resolved: said({ drop: true }) })];
    show(all, [...ones, ready("again", { repeat: weekly }), byAgent("open1")], {
      onConfirmAll,
      confirming: true,
    });

    await userEvent.click(
      screen.getByRole("button", { name: new RegExp(all.fill("confirmAllSaid", "2")) }),
    );

    expect(onConfirmAll).toHaveBeenCalledTimes(1);
    expect(onConfirmAll.mock.calls[0][0].map((one: Task) => one.id)).toEqual(["a1", "a2"]);
  });

  it("outside the said slice a said-not-doing task is not counted", async () => {
    const all = await load();
    const onConfirmAll = vi.fn();
    show(all, [ready("a1"), ready("a2"), ready("a3", { resolved: said({ drop: true }) })], {
      onConfirmAll,
    });

    await userEvent.click(
      screen.getByRole("button", { name: new RegExp(all.fill("confirmAllShown", "2")) }),
    );

    expect(onConfirmAll.mock.calls[0][0].map((one: Task) => one.id)).toEqual(["a1", "a2"]);
  });
});
