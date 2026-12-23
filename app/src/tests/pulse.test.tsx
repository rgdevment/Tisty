import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { List } from "../core";
import { t, type Word } from "../locales";
import Pulse from "../ui/Pulse";

const lists: List[] = [
  { id: "01A", name: "Casa", order: "a0" },
  { id: "01B", name: "Trabajo", order: "a1" },
];

const picked = () => ({
  list: vi.fn(),
  quadrants: vi.fn(),
  open: vi.fn(),
});

const show = (counts: Record<string, number>, hands = picked()) => {
  render(
    <Pulse
      shape="tabs"
      counts={counts}
      lists={lists}
      ahead={[]}
      routines={[]}
      papers={3}
      onList={hands.list}
      onQuadrants={hands.quadrants}
      onOpen={hands.open}
    />,
  );
  return hands;
};

const tab = (name: Word) => userEvent.click(screen.getByRole("tab", { name: t(name) }));

describe("the day beside the list", () => {
  it("leaves the day's four counts to the sidebar, which already shows them", () => {
    show({ overdue: 2, late: 3, dueToday: 5, upcoming: 9 });

    expect(screen.queryByText("The day")).toBeNull();
    expect(screen.queryByText("overdue")).toBeNull();
    expect(screen.queryByText("ahead")).toBeNull();
  });

  it("takes each quadrant from the tally, and opens Priorities from any of them", async () => {
    const hands = show({ do: 4, decide: 1, delegate: 0, minor: 2, quadrants: 7 });

    await tab("quadrants");
    await userEvent.click(screen.getByRole("button", { name: "Do4" }));

    expect(hands.quadrants).toHaveBeenCalled();
    expect(screen.getByRole("button", { name: "Unclassified7" })).toBeTruthy();
  });

  it("keeps «unclassified» out of the way where every task has a priority", () => {
    show({ do: 1, quadrants: 0 });

    expect(screen.queryByText("Unclassified")).toBeNull();
  });

  it("names only the lists holding something, busiest first", async () => {
    const hands = show({ "01A": 1, "01B": 6 });
    await tab("lists");

    const named = screen
      .getAllByRole("button", { name: /Casa|Trabajo/ })
      .map((one) => one.textContent);
    expect(named).toEqual(["Trabajo6", "Casa1"]);
    expect(hands.list).not.toHaveBeenCalled();
  });

  it("carries no tags, which the sidebar already reaches", () => {
    show({ all: 12 });

    expect(screen.queryByText("Tags")).toBeNull();
    expect(screen.queryAllByRole("button", { name: /^#/ })).toHaveLength(0);
  });

  it("gathers what is left over as figures, not as a second way in", async () => {
    show({ all: 12, inbox: 3, undated: 4, routines: 2, archive: 30 });
    await tab("lists");

    expect(screen.getByText("With no date").parentElement?.textContent).toBe("With no date4");
    expect(screen.getByText("Archived").parentElement?.textContent).toBe("Archived30");
    expect(screen.queryByRole("button", { name: /Archived/ })).toBeNull();
  });
});
