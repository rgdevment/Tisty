import { fireEvent, render, screen, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { adopt, t } from "../locales";
import SideRail from "../ui/SideRail";
import SideTasks from "../ui/SideTasks";
import type { Chosen } from "../views";

const core = vi.hoisted(() => ({ sow: vi.fn() }));
vi.mock("../core", async (real) => ({
  ...(await real<typeof import("../core")>()),
  sow: () => core.sow(),
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve([]) }));

beforeEach(() => {
  adopt("en");
  localStorage.clear();
  core.sow.mockReset();
  core.sow.mockResolvedValue(undefined);
});

const tasks = (more: Partial<Parameters<typeof SideTasks>[0]> = {}) => {
  const onChoose = vi.fn();
  render(
    <SideTasks
      counts={{}}
      lists={[]}
      tags={[]}
      chosen={{ named: "tasks" } as Chosen}
      leaning="docs"
      onLean={vi.fn()}
      onChoose={onChoose}
      query=""
      onSearch={vi.fn()}
      {...more}
    />,
  );
  return onChoose;
};

const nav = () => screen.getByRole("navigation", { name: t("tasksViews") });

describe("the views nav of the tasks", () => {
  it("keeps eight cells and no capture button inside", () => {
    tasks();

    expect(nav().className).toContain("grid-cols-8");
    expect(within(nav()).getAllByRole("button")).toHaveLength(8);
    expect(within(nav()).queryByRole("button", { name: t("captureNew") })).toBeNull();
  });

  it("puts the capture button in the header row, before the chevron", () => {
    tasks();
    const plus = screen.getByRole("button", { name: t("captureNew") });
    const chevron = screen.getByRole("button", { name: t("growTasks") });

    expect(nav().contains(plus)).toBe(false);
    expect(plus.parentElement).toBe(chevron.parentElement?.parentElement);
    expect(plus.compareDocumentPosition(chevron) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it("opens the quick capture from the header button", () => {
    tasks();

    fireEvent.click(screen.getByRole("button", { name: t("captureNew") }));

    expect(core.sow).toHaveBeenCalledTimes(1);
  });

  it("tolerates a quick capture that fails", async () => {
    core.sow.mockRejectedValue(new Error("no window"));
    tasks();

    fireEvent.click(screen.getByRole("button", { name: t("captureNew") }));
    await Promise.resolve();

    expect(core.sow).toHaveBeenCalledTimes(1);
  });

  it("keeps the capture button at the right when no task count is shown", () => {
    tasks({ counts: {} });
    expect(screen.getByRole("button", { name: t("captureNew") }).className).toContain("ml-auto");
  });

  it("does not push the capture button when a task count already does", () => {
    tasks({ counts: { tasks: 3 } });
    expect(screen.getByRole("button", { name: t("captureNew") }).className).not.toContain(
      "ml-auto",
    );
  });
});

describe("the Pick up cell", () => {
  it("opens Pick up", () => {
    const onChoose = tasks();

    fireEvent.click(within(nav()).getByRole("button", { name: t("pickup") }));

    expect(onChoose).toHaveBeenCalledWith({ named: "pickup" });
  });

  it("shows no badge and no number in its name when nothing is waiting", () => {
    tasks({ pickup: 0 });
    const cell = within(nav()).getByRole("button", { name: t("pickup") });

    expect(cell.querySelector("span")).toBeNull();
  });

  it("shows no badge when the number is not given", () => {
    tasks();

    expect(
      within(nav())
        .getByRole("button", { name: t("pickup") })
        .textContent?.trim(),
    ).toBe("");
  });

  it("shows the number as a badge and in its accessible name", () => {
    tasks({ pickup: 3 });
    const cell = within(nav()).getByRole("button", { name: `${t("pickup")} · 3` });

    expect(cell.getAttribute("title")).toBe(`${t("pickup")} · 3`);
    expect(cell.textContent?.trim()).toBe("3");
    expect(cell.querySelector("span")?.getAttribute("aria-hidden")).toBe("true");
  });

  it("marks it as the current view while open", () => {
    tasks({ chosen: { named: "pickup" } as Chosen });

    expect(
      within(nav())
        .getByRole("button", { name: t("pickup") })
        .getAttribute("aria-current"),
    ).toBe("page");
  });
});

describe("the Pick up button of the folded sidebar", () => {
  const rail = (pickup?: number, chosen: Chosen = { named: "tasks" } as Chosen) => {
    const onChoose = vi.fn();
    render(
      <SideRail
        lists={[]}
        papers={{ folders: [], docs: [] }}
        counts={{}}
        chosen={chosen}
        onChoose={onChoose}
        onReveal={vi.fn()}
        pickup={pickup}
      />,
    );
    return onChoose;
  };

  it("is there and opens Pick up", () => {
    const onChoose = rail();

    fireEvent.click(screen.getByRole("button", { name: t("pickup") }));

    expect(onChoose).toHaveBeenCalledWith({ named: "pickup" });
  });

  it("has no badge when nothing is waiting", () => {
    rail(0);

    expect(screen.getByRole("button", { name: t("pickup") }).textContent?.trim()).toBe("");
  });

  it("shows a badge with the number, and the number in its name", () => {
    rail(4);
    const button = screen.getByRole("button", { name: `${t("pickup")} · 4` });

    expect(button.textContent?.trim()).toBe("4");
  });

  it("caps a big number like the other badges", () => {
    rail(250);

    expect(screen.getByRole("button", { name: `${t("pickup")} · 250` }).textContent).toMatch(/\+/);
  });
});
