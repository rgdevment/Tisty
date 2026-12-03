import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Task } from "../core";
import { t } from "../locales";
import Detail from "../ui/Detail";
import TaskList from "../ui/TaskList";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: () => Promise.resolve() }));

afterEach(cleanup);

const task = (extra: Partial<Task> = {}): Task =>
  ({
    id: "01T",
    title: "Llamar al banco",
    status: "open",
    priority: "do",
    order: "a0",
    steps: [],
    log: [],
    tags: [],
    reminders: [],
    ...extra,
  }) as unknown as Task;

const detail = (one: Task, more: Record<string, unknown> = {}) =>
  render(
    <Detail
      task={one}
      lists={[]}
      known={[]}
      onCollapse={() => {}}
      onPatch={() => {}}
      onComplete={() => {}}
      onDiscard={() => {}}
      onReopen={() => {}}
      onStillOpen={() => {}}
      onErase={() => {}}
      onFold={() => {}}
      onReadAs={() => {}}
      onClose={() => {}}
      {...more}
    />,
  );

describe("copying the link from the task view", () => {
  it("offers Copy link behind the more button and runs it when picked", async () => {
    const copy = vi.fn();
    detail(task(), { onCopyLink: copy });

    await userEvent.click(screen.getByRole("button", { name: /^more$/i }));
    await userEvent.click(screen.getByRole("menuitem", { name: t("copyLink") }));

    expect(copy).toHaveBeenCalledTimes(1);
  });

  it("shows no more button on an open task when there is no link to copy", () => {
    detail(task());

    expect(screen.queryByRole("button", { name: /^more$/i })).toBeNull();
  });

  it("keeps Copy link last, after what acts on a settled task", async () => {
    detail(task({ status: "dropped" }), { onCopyLink: () => {} });

    await userEvent.click(screen.getByRole("button", { name: /^more$/i }));
    const items = screen.getAllByRole("menuitem");

    expect(items.length).toBeGreaterThan(1);
    expect(items[items.length - 1].textContent).toContain(t("copyLink"));
  });
});

const list = (more: Record<string, unknown> = {}) =>
  render(
    <TaskList
      tasks={[task({ id: "A", title: "Primera" }), task({ id: "B", title: "Segunda" })]}
      lists={[]}
      wholes={{}}
      title="Hoy"
      onSelect={vi.fn()}
      onComplete={vi.fn()}
      {...more}
    />,
  );

describe.each([
  ["a normal row", {}],
  ["a dense row", { dense: true }],
])("the menu of %s in a task list", (_name, extra) => {
  const row = () => screen.getByRole("listitem", { name: /Segunda/ });

  it("opens on right-click with the task and where it was clicked", () => {
    const onMenu = vi.fn();
    list({ ...extra, onMenu });

    fireEvent.contextMenu(row(), { clientX: 40, clientY: 70 });

    expect(onMenu).toHaveBeenCalledTimes(1);
    expect(onMenu.mock.calls[0][0].id).toBe("B");
    expect(onMenu.mock.calls[0][1]).toEqual({ x: 40, y: 70 });
  });

  it("opens from the keyboard with Shift+F10", () => {
    const onMenu = vi.fn();
    const onSelect = vi.fn();
    list({ ...extra, onMenu, onSelect });

    fireEvent.keyDown(row(), { key: "F10", shiftKey: true });

    expect(onMenu).toHaveBeenCalledTimes(1);
    expect(onMenu.mock.calls[0][0].id).toBe("B");
    expect(onSelect).not.toHaveBeenCalled();
  });

  it("opens from the keyboard with the context menu key", () => {
    const onMenu = vi.fn();
    list({ ...extra, onMenu });

    fireEvent.keyDown(row(), { key: "ContextMenu" });

    expect(onMenu).toHaveBeenCalledTimes(1);
  });

  it("leaves the browser's own menu alone when no menu is given", () => {
    list(extra);

    const allowed = fireEvent.contextMenu(row());

    expect(allowed).toBe(true);
  });
});
