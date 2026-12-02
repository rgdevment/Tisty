import { act, render, renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Settings, Task } from "../core";
import { fill, t } from "../locales";

const ipc = vi.hoisted(() => ({ quiet: [] as string[], fails: false }));

vi.mock("../core", () => ({
  settings: () =>
    ipc.fails ? Promise.reject(new Error("no")) : Promise.resolve({ quiet: ipc.quiet }),
}));

import { Head, Paws, QUIET, switched, TOLD, tell, useBeaver } from "../ui/Beaver";
import Cheer from "../ui/Cheer";

const task = { id: "01T", title: "Vacuna de Rina" } as Task;

beforeEach(() => {
  ipc.quiet = [];
  ipc.fails = false;
});

describe("Tisto, the beaver that peeks in", () => {
  it("comes unless the person turned it off, and stays away when settings cannot be read", async () => {
    const on = renderHook(() => useBeaver());
    await waitFor(() => expect(on.result.current).toBe(true));
    ipc.quiet = [QUIET];
    const off = renderHook(() => useBeaver());
    await waitFor(() => expect(off.result.current).toBe(false));
    ipc.quiet = [];
    ipc.fails = true;
    const unknown = renderHook(() => useBeaver());
    await act(async () => {});
    expect(unknown.result.current).toBe(false);
  });

  it("reads the settings again when the window comes back, so turning it off reaches every window", async () => {
    const seen = renderHook(() => useBeaver());
    await waitFor(() => expect(seen.result.current).toBe(true));
    ipc.quiet = [QUIET];
    window.dispatchEvent(new Event("focus"));
    await waitFor(() => expect(seen.result.current).toBe(false));
  });

  it("follows the switch in Settings at once, in the same window", async () => {
    const seen = renderHook(() => useBeaver());
    await waitFor(() => expect(seen.result.current).toBe(true));
    act(() => {
      window.dispatchEvent(new CustomEvent(TOLD, { detail: false }));
    });
    expect(seen.result.current).toBe(false);
  });

  it("turns off and on from its switch, keeping every other quiet wish, and tells the window", () => {
    const kept = { quiet: ["star"] } as unknown as Settings;
    const hushed = switched(kept);
    expect(hushed.quiet).toEqual(["star", QUIET]);
    expect(switched(hushed).quiet).toEqual(["star"]);

    const heard: boolean[] = [];
    const listen = (event: Event) => heard.push((event as CustomEvent<boolean>).detail);
    window.addEventListener(TOLD, listen);
    tell(hushed);
    tell(kept);
    window.removeEventListener(TOLD, listen);
    expect(heard).toEqual([false, true]);
  });

  it("draws its head and its paws with three fingers each", () => {
    const view = render(
      <>
        <Head className="one" />
        <Paws />
      </>,
    );
    expect(view.container.querySelector("svg.one")).not.toBeNull();
    expect(view.container.querySelectorAll(".paws .paw")).toHaveLength(2);
    expect(view.container.querySelectorAll(".paw i")).toHaveLength(6);
  });
});

describe("the notice when a task is done", () => {
  it("says the task is done and kept, undoes it, and leaves on its own", () => {
    const undone: string[] = [];
    let left = 0;
    const view = render(
      <Cheer
        task={task}
        onUndo={() => undone.push(task.id)}
        onDismiss={() => {
          left += 1;
        }}
      />,
    );
    expect(view.container.textContent).toContain("Vacuna de Rina");
    expect(view.container.querySelector("svg")).toBeNull();
    view.getByRole("button", { name: fill("cheerUndoWhich", "Vacuna de Rina") }).click();
    expect(undone).toEqual(["01T"]);
    act(() => {
      vi.advanceTimersByTime(5100);
    });
    expect(left).toBe(1);
  });
});

describe("the notice's wording by how the task ended", () => {
  const shown = (one: Partial<Task>) =>
    render(<Cheer task={{ ...task, ...one } as Task} onUndo={() => {}} onDismiss={() => {}} />);

  it("says a done task is done, with a tick", () => {
    const view = shown({ status: "done" });
    expect(view.getByText(t("done"))).toBeTruthy();
    expect(view.container.textContent).toContain("✓");
    expect(view.container.textContent).not.toContain("⊘");
  });

  it("says a dropped task is set aside, with a crossed circle", () => {
    const view = shown({ status: "dropped" });
    expect(view.getByText(t("cheerDropped"))).toBeTruthy();
    expect(view.container.textContent).toContain("⊘");
    expect(view.queryByText(t("done"))).toBeNull();
  });

  it("says a dropped repeating task had its repeat ended", () => {
    const view = shown({ status: "dropped", repeat: {} as Task["repeat"] });
    expect(view.getByText(t("cheerEnded"))).toBeTruthy();
    expect(view.queryByText(t("cheerDropped"))).toBeNull();
  });

  it("undoes a dropped task from its button", () => {
    const undone = vi.fn();
    const view = render(
      <Cheer task={{ ...task, status: "dropped" } as Task} onUndo={undone} onDismiss={() => {}} />,
    );
    view.getByRole("button", { name: fill("cheerUndoWhich", "Vacuna de Rina") }).click();
    expect(undone).toHaveBeenCalledTimes(1);
  });
});
