import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { Task } from "../core";
import Fields from "../ui/Fields";

function task(over: Partial<Task>): Task {
  return {
    id: "t1",
    title: "tomar la paroxetina",
    status: "open",
    priority: "unset",
    order: "a0",
    reminders: [{ at: "2026-08-13T09:00:00", has_time: true, tz: "Europe/Madrid" }],
    ...over,
  } as Task;
}

function put(one: Task) {
  render(<Fields task={one} lists={[]} known={[]} onPatch={vi.fn()} />);
}

describe("a reminder on a repeating task", () => {
  it("says the cadence, because that is what it does", () => {
    put(task({ repeat: { from: "done", each: { every: 1, unit: "day" } } }));

    expect(screen.getByText(/↻ every day · .*9:00/)).toBeTruthy();
  });

  it("keeps the hour, which is the part that matters for a medicine", () => {
    put(task({ repeat: { from: "done", each: { every: 1, unit: "day" } } }));

    expect(screen.getByText(/9:00/)).toBeTruthy();
  });

  it("still names the day when the task does not repeat", () => {
    put(task({}));

    expect(screen.queryByText(/↻ .*9:00/)).toBeNull();
  });

  it("draws its icon as a line and names what its button removes", () => {
    put(
      task({
        date: { at: "2026-08-13T00:00:00", has_time: false, tz: "Europe/Madrid", floating: true },
      }),
    );

    expect(screen.getByRole("button", { name: /^remove reminder .*9:00/i })).toBeTruthy();
    for (const said of [screen.getByText(/9:00/), screen.getByText(/^reminder$/)])
      expect(said.querySelector("svg.glyph")).not.toBeNull();
    expect(document.body.textContent).not.toMatch(/[⏰📅]/u);
  });
});
