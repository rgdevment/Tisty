import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { Task, Whole } from "../core";
import { t } from "../locales";
import TaskList from "../ui/TaskList";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve([]) }));

const task = (id: string, title: string, more: Partial<Task> = {}): Task => ({
  id,
  title,
  status: "open",
  priority: "unset",
  order: id,
  tags: [],
  steps: [],
  log: [],
  reminders: [],
  ...more,
});

const whole: Whole = { title: "move house", open: 2, closed: 0 };

const listed = (tasks: Task[], heldUp?: Record<string, boolean>) =>
  render(
    <TaskList
      tasks={tasks}
      lists={[]}
      wholes={{ W: whole }}
      heldUp={heldUp}
      title="Casa"
      onSelect={vi.fn()}
      onComplete={vi.fn()}
    />,
  );

const row = (title: string) =>
  screen.getAllByRole("listitem").find((one) => one.textContent?.includes(title)) as HTMLElement;

describe("a blocked task in a list", () => {
  it("shows the mark in its row and says it in the row's own name", () => {
    listed([task("A", "ship the build"), task("B", "write the notes")], { A: true });

    expect(row("ship the build").textContent).toContain(t("heldUp"));
    expect(row("ship the build").getAttribute("aria-label")).toContain(t("heldUp"));
  });

  it("shows nothing on a task that is not blocked", () => {
    listed([task("A", "ship the build"), task("B", "write the notes")], { A: true });

    expect(row("write the notes").textContent).not.toContain(t("heldUp"));
    expect(row("write the notes").getAttribute("aria-label")).not.toContain(t("heldUp"));
  });

  it("shows nothing when no task is blocked", () => {
    listed([task("A", "ship the build")]);

    expect(screen.queryByText(t("heldUp"))).toBeNull();
  });

  it("shows nothing on a closed task even if it was marked", () => {
    listed([task("A", "ship the build", { status: "done" })], { A: true });

    expect(row("ship the build").textContent).not.toContain(t("heldUp"));
  });

  it("shows the mark on a part under its whole and only there", () => {
    listed(
      [
        task("W", "move house"),
        task("P", "pack boxes", { part_of: "W" }),
        task("Q", "hire a van", { part_of: "W" }),
      ],
      { P: true },
    );

    expect(row("pack boxes").textContent).toContain(t("heldUp"));
    expect(row("pack boxes").getAttribute("aria-label")).toContain(t("heldUp"));
    expect(row("hire a van").textContent).not.toContain(t("heldUp"));
    expect(row("move house").getAttribute("aria-label")).not.toContain(t("heldUp"));
  });
});
