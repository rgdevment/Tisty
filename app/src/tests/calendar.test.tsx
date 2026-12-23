import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { adopt } from "../locales";
import Calendar from "../ui/Calendar";

const show = (value?: string) => {
  const onPick = vi.fn();
  render(<Calendar inline value={value} onPick={onPick} onClear={vi.fn()} onClose={vi.fn()} />);
  return onPick;
};

const iso = (day?: number) => {
  const on = new Date();
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${on.getFullYear()}-${pad(on.getMonth() + 1)}-${pad(day ?? on.getDate())}`;
};

// Another day of the month this calendar is already showing. Reaching into the next month
// would scroll today out of view, which is a different question from the one being asked.
const anotherDay = () => {
  const today = new Date().getDate();
  return today > 14 ? today - 3 : today + 3;
};

const marked = () => screen.getByRole("button", { current: "date" as never });

describe("knowing which day is today", () => {
  it("marks today, so you can see where you are standing", () => {
    show();

    expect(marked().textContent).toBe(String(new Date().getDate()));
  });

  it("dresses it in one colour, not two that fight over which wins", () => {
    show();
    const classes = marked().className.split(/\s+/);

    expect(classes.filter((one) => /^text-(ink|faint|accent|bg)$/.test(one))).toEqual([
      "text-accent",
    ]);
  });

  it("still marks today when another day is the chosen one", () => {
    show(iso(anotherDay()));

    expect(marked().textContent).toBe(String(new Date().getDate()));
  });

  it("lets the chosen day keep its own look when it is today", () => {
    show(iso());
    const chosen = marked();

    expect(chosen.className).toContain("bg-accent");
    expect(chosen.className.split(/\s+/)).toContain("text-bg");
  });
});

describe("walking the days with the keyboard", () => {
  const FEB = "2026-02-11";
  const named = () => document.activeElement?.getAttribute("aria-label");
  const day = (name: string) => screen.getByRole("button", { name });
  const stops = () =>
    within(screen.getByRole("grid"))
      .getAllByRole("button")
      .filter((one) => one.tabIndex === 0);

  afterEach(() => adopt("en-US"));

  it("is one stop for Tab, on the chosen day", async () => {
    show(FEB);

    expect(stops()).toEqual([day("Wednesday, February 11, 2026")]);
    await userEvent.tab();
    await userEvent.tab();
    await userEvent.tab();
    expect(named()).toBe("Wednesday, February 11, 2026");
    await userEvent.tab();
    expect(document.activeElement).toBe(screen.getByRole("button", { name: "Today" }));
  });

  it("stops on today when nothing is chosen, and on the first of a month with neither", async () => {
    show();
    expect(stops()).toEqual([marked()]);

    await userEvent.click(screen.getByRole("button", { name: "Next month" }));

    expect(stops().map((one) => one.textContent)).toEqual(["1"]);
    expect(document.activeElement).toBe(screen.getByRole("button", { name: "Next month" }));
  });

  it.each([
    ["{ArrowRight}", "Thursday, February 12, 2026"],
    ["{ArrowLeft}", "Tuesday, February 10, 2026"],
    ["{ArrowDown}", "Wednesday, February 18, 2026"],
    ["{ArrowUp}", "Wednesday, February 4, 2026"],
    ["{Home}", "Sunday, February 8, 2026"],
    ["{End}", "Saturday, February 14, 2026"],
    ["{PageDown}", "Wednesday, March 11, 2026"],
    ["{PageUp}", "Sunday, January 11, 2026"],
  ])("moves with %s", async (key, to) => {
    show(FEB);
    day("Wednesday, February 11, 2026").focus();

    await userEvent.keyboard(key);

    expect(named()).toBe(to);
    expect(stops()).toEqual([document.activeElement]);
  });

  it("turns the month when the arrows walk out of it", async () => {
    show("2026-02-28");
    day("Saturday, February 28, 2026").focus();

    await userEvent.keyboard("{ArrowRight}");

    expect(named()).toBe("Sunday, March 1, 2026");
    expect(screen.getByText("March 2026")).toBeTruthy();
  });

  it("keeps to the last day of a shorter month", async () => {
    show("2026-01-31");
    day("Saturday, January 31, 2026").focus();

    await userEvent.keyboard("{PageDown}");

    expect(named()).toBe("Saturday, February 28, 2026");
  });

  it("stops on a day chosen elsewhere after walking", async () => {
    const at = (value: string) => (
      <Calendar inline value={value} onPick={vi.fn()} onClear={vi.fn()} onClose={vi.fn()} />
    );
    const { rerender } = render(at(FEB));
    day("Wednesday, February 11, 2026").focus();
    await userEvent.keyboard("{ArrowRight}");

    rerender(at("2026-02-20"));

    expect(stops()).toEqual([day("Friday, February 20, 2026")]);
  });

  it("walks on from a day of the next month once it is chosen", async () => {
    const at = (value: string) => (
      <Calendar inline value={value} onPick={vi.fn()} onClear={vi.fn()} onClose={vi.fn()} />
    );
    const { rerender } = render(at(FEB));
    await userEvent.click(day("Monday, March 2, 2026"));
    rerender(at("2026-03-02"));

    await userEvent.keyboard("{ArrowRight}");

    expect(named()).toBe("Tuesday, March 3, 2026");
  });

  it("picks the day it stands on, once", async () => {
    const onPick = show(FEB);
    day("Wednesday, February 11, 2026").focus();

    await userEvent.keyboard("{ArrowRight}{Enter}");

    expect(onPick.mock.calls).toEqual([["2026-02-12"]]);
  });

  it("names each day whole, in the language of the app", () => {
    adopt("es");
    show(FEB);

    expect(day("miércoles, 11 de febrero de 2026").textContent).toBe("11");
    expect(day("miércoles, 11 de febrero de 2026").closest("[aria-selected=true]")).toBeTruthy();
  });
});
