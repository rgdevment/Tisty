import { act, cleanup, fireEvent, render, renderHook, screen } from "@testing-library/react";
import type { OpenAsked } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import PluginWrote, { LINGERS } from "../plugins/PluginWrote";
import { dismissed, told, useWrote } from "../plugins/wrote";

function now() {
  const shown = renderHook(() => useWrote());
  const all = shown.result.current;
  shown.unmount();
  return all;
}

function clear() {
  for (const one of now()) dismissed(one.plugin);
}

beforeEach(clear);
afterEach(() => {
  cleanup();
  clear();
  vi.useRealTimers();
});

describe("wrote", () => {
  it("groups the writes of one plugin into one entry with every id", () => {
    act(() => {
      told("kanban-board", "T1");
      told("kanban-board", "T2");
    });
    expect(now()).toMatchObject([{ plugin: "kanban-board", tasks: ["T1", "T2"] }]);
  });

  it("does not double an id it already told, and moves it last", () => {
    act(() => {
      told("kanban-board", "T1");
      told("kanban-board", "T2");
      told("kanban-board", "T1");
    });
    expect(now()[0]?.tasks).toEqual(["T2", "T1"]);
  });

  it("keeps one entry per plugin", () => {
    act(() => {
      told("kanban-board", "T1");
      told("calendar-view", "T9");
    });
    expect(
      now()
        .map((one) => one.plugin)
        .sort(),
    ).toEqual(["calendar-view", "kanban-board"]);
  });

  it("stamps the time of the last write", () => {
    act(() => {
      told("kanban-board", "T1", 100);
      told("kanban-board", "T2", 200);
    });
    expect(now()[0]?.at).toBe(200);
  });

  it("drops a plugin's entry once dismissed and leaves the others", () => {
    act(() => {
      told("kanban-board", "T1");
      told("calendar-view", "T9");
      dismissed("kanban-board");
    });
    expect(now().map((one) => one.plugin)).toEqual(["calendar-view"]);
  });
});

describe("PluginWrote", () => {
  it("shows nothing when no plugin wrote", () => {
    const { container } = render(<PluginWrote />);
    expect(container.innerHTML).toBe("");
  });

  it("tells the person a plugin changed a task and opens the last one", () => {
    const open = vi.fn();
    const find = vi.fn((asked: OpenAsked) => ({
      read: ["tasks.get", asked.task ?? ""] as const,
      open,
    }));
    render(<PluginWrote onOpen={find} />);
    act(() => told("kanban-board", "T1"));

    expect(screen.getByRole("status").textContent).toContain("kanban-board");
    fireEvent.click(screen.getByRole("button", { name: "See" }));

    expect(find).toHaveBeenCalledWith({ task: "T1" });
    expect(open).toHaveBeenCalledOnce();
    expect(now()).toEqual([]);
  });

  it("closes on its own after a while", () => {
    vi.useFakeTimers();
    render(<PluginWrote />);
    act(() => told("kanban-board", "T1"));
    expect(screen.queryByRole("status")).not.toBeNull();

    act(() => vi.advanceTimersByTime(LINGERS + 1));

    expect(screen.queryByRole("status")).toBeNull();
  });
});
