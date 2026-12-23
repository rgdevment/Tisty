import { fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import SideFrame, { type SideAct, type SideGroup } from "../ui/SideFrame";
import type { RightBar } from "../windowLook";

const SHAPES: RightBar[] = ["tabs", "whole", "rail"];

const groups: SideGroup[] = [
  { key: "one", label: "One", glyph: "list", body: <button type="button">in one</button> },
  {
    key: "two",
    label: "Two",
    glyph: "tune",
    folds: true,
    body: <button type="button">in two</button>,
  },
  { key: "three", label: "Three", glyph: "info", body: <button type="button">in three</button> },
];

const picked = vi.fn();
const acts: SideAct[] = [
  { key: "export", label: "Out", glyph: "download", opensMenu: true, onPick: picked },
  { key: "apart", label: "Apart", glyph: "window", busy: true, onPick: picked },
];

const show = (shape: RightBar) =>
  render(<SideFrame shape={shape} label="About" groups={groups} acts={acts} />);

const user = () => userEvent.setup();

type User = ReturnType<typeof user>;

const reached: Record<RightBar, (who: User, name: string) => Promise<HTMLElement>> = {
  tabs: async (who, name) => {
    await who.click(screen.getByRole("tab", { name }));
    return screen.getByRole("tabpanel", { name });
  },
  whole: async (who, name) => {
    const summary = document.querySelector("summary");
    if (summary?.textContent !== name) return screen.getByRole("region", { name });
    const fold = summary.parentElement as HTMLDetailsElement;
    if (!fold.open) await who.click(summary);
    expect(fold.open).toBe(true);
    return fold;
  },
  rail: async (who, name) => {
    await who.click(screen.getByRole("button", { name }));
    return screen.getByRole("region", { name });
  },
};

beforeEach(() => picked.mockClear());

describe("the three shapes of the floating panel", () => {
  it("keeps what it lends to a dialog out of the panel, which lets presses through", () => {
    render(
      <SideFrame shape="tabs" label="About" groups={[]}>
        <p>lent</p>
      </SideFrame>,
    );

    expect(screen.getByText("lent").closest("aside")).toBeNull();
  });

  it.each(SHAPES)("holds every group and every action as %s", async (shape) => {
    const who = user();
    show(shape);

    expect(screen.getByRole("complementary", { name: "About" })).toBeTruthy();
    for (const [name, inside] of [
      ["One", "in one"],
      ["Two", "in two"],
      ["Three", "in three"],
    ]) {
      const held = await reached[shape](who, name);
      expect(within(held).getByRole("button", { name: inside })).toBeTruthy();
    }
    for (const one of acts) {
      picked.mockClear();
      const button = screen.getByRole("button", { name: one.label });
      await who.click(button);
      expect(picked).toHaveBeenCalledWith(button);
      expect(button.getAttribute("aria-haspopup")).toBe(one.opensMenu ? "menu" : null);
      expect(button.getAttribute("aria-busy")).toBe(one.busy ? "true" : null);
    }
  });
});

describe("a panel that lies over the page", () => {
  it.each(SHAPES)("says so as %s, and only then", (shape) => {
    const { rerender } = render(<SideFrame shape={shape} label="About" groups={groups} />);
    const frame = () => screen.getByRole("complementary", { name: "About" });
    expect(frame().hasAttribute("data-over")).toBe(false);

    rerender(<SideFrame shape={shape} label="About" groups={groups} over />);
    expect(frame().hasAttribute("data-over")).toBe(true);
  });
});

describe("the panel as tabs", () => {
  const tab = (name: string) => screen.getByRole("tab", { name });
  const selected = () =>
    screen.getAllByRole("tab").map((one) => one.getAttribute("aria-selected") === "true");

  it("names its tabs, ties each to its panel and keeps the hidden ones mounted", () => {
    show("tabs");

    expect(screen.getByRole("tablist", { name: "About" })).toBeTruthy();
    expect(selected()).toEqual([true, false, false]);
    for (const one of screen.getAllByRole("tab")) {
      const panel = document.getElementById(one.getAttribute("aria-controls") ?? "");
      expect(panel?.getAttribute("role")).toBe("tabpanel");
      expect(panel?.getAttribute("aria-labelledby")).toBe(one.id);
      expect(panel?.hidden).toBe(one.getAttribute("aria-selected") !== "true");
    }
    expect(screen.getByText("in two")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "in two" })).toBeNull();
  });

  it("leaves one tab in the tab order, the selected one", async () => {
    show("tabs");
    const order = () => screen.getAllByRole("tab").map((one) => one.tabIndex);

    expect(order()).toEqual([0, -1, -1]);
    await userEvent.click(tab("Three"));
    expect(order()).toEqual([-1, -1, 0]);
  });

  it("moves the selection and the focus with the arrows, Home and End, going round", async () => {
    show("tabs");
    tab("One").focus();
    const press = async (key: string, to: string) => {
      await userEvent.keyboard(`{${key}}`);
      expect(document.activeElement).toBe(tab(to));
      expect(tab(to).getAttribute("aria-selected")).toBe("true");
      expect(screen.getByRole("tabpanel", { name: to })).toBeTruthy();
    };

    await press("ArrowRight", "Two");
    await press("ArrowRight", "Three");
    await press("ArrowRight", "One");
    await press("ArrowLeft", "Three");
    await press("Home", "One");
    await press("End", "Three");
  });
});

describe("the panel shown whole", () => {
  it("names each group by its heading, and folds the folding one shut", () => {
    show("whole");

    for (const name of ["One", "Three"]) {
      const held = screen.getByRole("region", { name });
      expect(within(held).getByRole("heading", { name })).toBeTruthy();
    }
    expect(screen.queryByRole("region", { name: "Two" })).toBeNull();
    const fold = document.querySelector("details") as HTMLDetailsElement;
    expect(fold.open).toBe(false);
    expect(fold.querySelector("summary")?.textContent).toBe("Two");
    expect(screen.queryByRole("tab")).toBeNull();
  });
});

describe("the panel as a rail", () => {
  const seat = (name: string) => screen.getByRole("button", { name });
  const flyout = () => screen.queryByRole("region");

  it("is one vertical toolbar, walked with the up and down arrows", async () => {
    show("rail");
    const bar = screen.getByRole("toolbar", { name: "About" });
    expect(bar.getAttribute("aria-orientation")).toBe("vertical");
    expect(
      within(bar)
        .getAllByRole("button")
        .map((one) => one.tabIndex),
    ).toEqual([0, -1, -1, -1, -1]);
    seat("One").focus();
    const press = async (key: string, to: string) => {
      await userEvent.keyboard(`{${key}}`);
      expect(document.activeElement).toBe(seat(to));
      expect(seat(to).tabIndex).toBe(0);
    };

    await press("ArrowDown", "Two");
    await press("ArrowUp", "One");
    await press("ArrowUp", "Apart");
    await press("ArrowDown", "One");
    await press("End", "Apart");
    await press("Home", "One");
    expect(flyout()).toBeNull();
  });

  it("opens one flyout at a time, says so on its button and takes the focus into it", async () => {
    show("rail");
    expect(seat("One").getAttribute("aria-expanded")).toBe("false");

    await userEvent.click(seat("One"));
    const first = screen.getByRole("region", { name: "One" });
    expect(seat("One").getAttribute("aria-expanded")).toBe("true");
    expect(seat("One").getAttribute("aria-controls")).toBe(first.id);
    expect(document.activeElement).toBe(first);

    await userEvent.click(seat("Two"));
    expect(screen.getAllByRole("region")).toHaveLength(1);
    expect(document.activeElement).toBe(screen.getByRole("region", { name: "Two" }));
    expect(seat("One").getAttribute("aria-expanded")).toBe("false");

    await userEvent.click(seat("Two"));
    expect(flyout()).toBeNull();
  });

  it("closes the flyout on Escape and gives the focus back to its button", async () => {
    show("rail");
    await userEvent.click(seat("Two"));
    screen.getByRole("button", { name: "in two" }).focus();

    await userEvent.keyboard("{Escape}");

    expect(flyout()).toBeNull();
    expect(document.activeElement).toBe(seat("Two"));
    expect(seat("Two").getAttribute("aria-expanded")).toBe("false");
  });

  it("closes the flyout on a press outside it, and not on one inside", async () => {
    show("rail");
    await userEvent.click(seat("One"));

    fireEvent.mouseDown(screen.getByRole("button", { name: "in one" }));
    expect(flyout()).not.toBeNull();

    fireEvent.mouseDown(document.body);
    expect(flyout()).toBeNull();
  });

  it.each(["menu", "dialog"])(
    "stays open for a press inside a %s drawn elsewhere",
    async (role) => {
      show("rail");
      await userEvent.click(seat("One"));
      const lent = document.body.appendChild(document.createElement("div"));
      lent.setAttribute("role", role);
      const inside = lent.appendChild(document.createElement("span"));

      fireEvent.mouseDown(inside);

      expect(flyout()).not.toBeNull();
      lent.remove();
    },
  );

  it("shuts the flyout when an action is picked", async () => {
    show("rail");
    await userEvent.click(seat("One"));

    await userEvent.click(seat("Out"));

    expect(flyout()).toBeNull();
    expect(picked).toHaveBeenCalledTimes(1);
  });
});
