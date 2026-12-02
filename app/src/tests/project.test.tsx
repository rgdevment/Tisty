import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Task } from "../core";
import { seeing } from "../desk";
import { fill, t } from "../locales";
import { SliceBar } from "../ui/Bars";
import { A_COLUMN, asView } from "../views";

const asked = vi.hoisted(() => ({ ids: [] as string[] }));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    if (cmd === "task_of") {
      asked.ids.push(String(args?.id));
      return Promise.resolve({ id: args?.id, title: "Mudanza cerrada", status: "done" });
    }
    return Promise.resolve(null);
  },
}));

const task = (over: Partial<Task>) => ({ id: "01T", title: "Cajas", ...over }) as Task;
const counts = { tasks: 7, all: 9, upcoming: 3, repeating: 1 };

describe("a view narrowed to one project", () => {
  it("asks the core for the whole beside the slice and the lists", () => {
    expect(asView({ named: "tasks", slice: "all", whole: "01W" })).toEqual({
      most: A_COLUMN,
      whole: "01W",
    });
    expect(asView({ named: "tasks", slice: "today", lists: ["01A"], whole: "01W" })).toEqual({
      window: "today",
      lists: ["01A"],
      whole: "01W",
      most: A_COLUMN,
    });
  });

  it("asks for no whole, and no empty lists, when none is chosen", () => {
    expect(asView({ named: "tasks", slice: "all", lists: [] })).toEqual({ most: A_COLUMN });
  });
});

describe("seeing a task", () => {
  it("sends a part to its project, whatever list it sits in", () => {
    expect(seeing(task({ part_of: "01W", list: "01A" }))).toEqual({
      named: "tasks",
      slice: "all",
      whole: "01W",
    });
  });

  it("keeps a listed task in its list and an unlisted one in all tasks", () => {
    expect(seeing(task({ list: "01A" }))).toEqual({ named: "lists", list: "01A" });
    expect(seeing(task({}))).toEqual({ named: "tasks", slice: "all" });
  });
});

describe("the slice bar inside a project", () => {
  const setChosen = vi.fn();
  const setSelected = vi.fn();
  const whole = task({ id: "01W", title: "Mudanza" });

  beforeEach(() => {
    window.localStorage.clear();
    setChosen.mockClear();
    setSelected.mockClear();
    asked.ids = [];
  });

  const show = (tasks: Task[] = [whole], lists?: string[]) =>
    render(
      <SliceBar
        chosen={{ named: "tasks", slice: "all", whole: "01W", lists }}
        counts={counts}
        lists={[]}
        tasks={tasks}
        setChosen={setChosen}
        setSelected={setSelected}
      />,
    );

  const chip = (name = "Mudanza") =>
    screen.getByRole("button", { name: fill("projectClear", name) });

  it("shows the whole's title as a pressed chip", () => {
    show();

    expect(chip().getAttribute("aria-pressed")).toBe("true");
    expect(chip().textContent).toContain("Mudanza");
  });

  it("drops the project in one click and nothing else", async () => {
    show([whole], ["01A"]);
    await userEvent.click(chip());

    expect(setChosen).toHaveBeenCalledWith({
      named: "tasks",
      slice: "all",
      lists: ["01A"],
      whole: undefined,
    });
    expect(setSelected).toHaveBeenCalledWith(undefined);
  });

  it("keeps the project when another slice is picked", async () => {
    show();
    await userEvent.click(screen.getByRole("button", { name: new RegExp(`^${t("upcoming")}`) }));

    expect(setChosen).toHaveBeenCalledWith(
      expect.objectContaining({ slice: "upcoming", whole: "01W" }),
    );
  });

  it("shows no counts, which are kept by list and would be wrong here", () => {
    show();

    expect(screen.getByRole("button", { name: new RegExp(`^${t("today")}`) }).textContent).toBe(
      t("today"),
    );
    expect(screen.getByRole("button", { name: new RegExp(`^${t("sliceAll")}`) }).textContent).toBe(
      t("sliceAll"),
    );
  });

  it("shows the counts again outside a project and no chip", () => {
    render(
      <SliceBar
        chosen={{ named: "tasks", slice: "all" }}
        counts={counts}
        lists={[]}
        setChosen={setChosen}
        setSelected={setSelected}
      />,
    );

    expect(screen.getByRole("button", { name: new RegExp(`^${t("sliceAll")}`) }).textContent).toBe(
      `${t("sliceAll")}9`,
    );
    expect(screen.queryByRole("button", { name: /Show every task, not only/ })).toBeNull();
  });

  it("asks for the whole's title when the view does not list it", async () => {
    show([]);

    expect(chip(t("projectOnly"))).toBeTruthy();
    await waitFor(() => expect(chip("Mudanza cerrada")).toBeTruthy());
    expect(asked.ids).toEqual(["01W"]);
  });

  it("does not ask when the whole is already listed", () => {
    show();

    expect(asked.ids).toEqual([]);
  });
});
