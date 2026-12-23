import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { List, Task } from "../core";
import Fields from "../ui/Fields";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));

const lists = ["Home", "Work", "Trips"].map(
  (name) => ({ id: name, name, archived: false, order: name }) as List,
);

const task = (extra: Partial<Task> = {}): Task =>
  ({
    id: "01T",
    title: "take out the rubbish",
    status: "open",
    priority: "unset",
    order: "a0",
    tags: [],
    reminders: [],
    ...extra,
  }) as unknown as Task;

const show = (extra: Partial<Task> = {}, onPatch = vi.fn()) => {
  render(
    <main tabIndex={-1}>
      <Fields task={task(extra)} lists={lists} known={["bills", "garden"]} onPatch={onPatch} />
      <iframe title="the page" />
    </main>,
  );
  return onPatch;
};

const chip = (name: RegExp) => screen.getByRole("button", { name });
const press = (keys: string) => userEvent.keyboard(keys);
const open = async (name: RegExp) => {
  chip(name).focus();
  await press("{Enter}");
};
const here = () => document.activeElement?.textContent;
const field = () => screen.getByRole("textbox");

describe("walking a field's sheet with the keyboard", () => {
  it("opens the lists on the one the task is in", async () => {
    show({ list: "Work" });
    await open(/@ Work/);

    expect(here()).toBe("Work");
    expect(document.activeElement?.getAttribute("aria-checked")).toBe("true");
  });

  it("opens on the first one when the task is in none", async () => {
    show();
    await open(/@ list/);

    expect(here()).toBe("Home");
  });

  it("opens the priorities and the cadences on the current one", async () => {
    show({ priority: "delegate", repeat: { from: "due", each: { every: 2, unit: "week" } } });

    await open(/! Delegate/);
    expect(here()).toBe("Delegate");
    await press("{Escape}");

    await open(/every 2 weeks/);
    expect(here()).toBe("every 2 weeks");
  });

  it("walks the choices, the new name among them, with the arrows, Home and End", async () => {
    show();
    await open(/@ list/);

    await press("{ArrowDown}");
    expect(here()).toBe("Work");
    await press("{End}");
    expect(here()).toBe("Trips");
    await press("{ArrowDown}");
    expect(document.activeElement).toBe(field());
    await press("{ArrowDown}");
    expect(here()).toBe("Home");
    await press("{End}{Home}");
    expect(here()).toBe("Home");
    await press("{ArrowUp}{ArrowUp}");
    expect(here()).toBe("Trips");
  });

  it("takes the choice it stands on", async () => {
    const onPatch = show();
    await open(/@ list/);

    await press("{ArrowDown}{Enter}");

    expect(onPatch.mock.calls).toEqual([[{ list: "Work" }]]);
    expect(document.activeElement).toBe(chip(/@ list/));
  });

  it("leaves a field its letters, Home and End", async () => {
    show();
    await open(/@ list/);
    await press("{Tab}");

    await press("orts{Home}P{End}!");

    expect((field() as HTMLInputElement).value).toBe("Ports!");
    expect(document.activeElement).toBe(field());
  });

  it("starts the tags on what is typed and goes down to the ones offered", async () => {
    const onPatch = show();
    await open(/# tag/);
    expect(document.activeElement).toBe(field());

    await press("gar{ArrowDown}{Enter}");

    expect(onPatch).toHaveBeenCalledWith({ addTag: "garden" });
  });

  it("leaves the hour its own arrows", async () => {
    show();
    await open(/☀/);
    const hour = screen.getByLabelText("At what time");
    expect(document.activeElement).toBe(hour);

    await press("{ArrowDown}");

    expect(document.activeElement).toBe(hour);
  });

  it("walks the reminders offered", async () => {
    show({
      date: { at: "2099-08-11T10:00:00", tz: "UTC", floating: true, has_time: true },
    } as Partial<Task>);
    await open(/reminder/);
    const first = here();

    await press("{ArrowDown}");
    expect(here()).not.toBe(first);
    await press("{Home}");
    expect(here()).toBe(first);
  });

  it("keeps the focus inside when a reminder goes on to its calendar", async () => {
    show();
    await open(/reminder/);

    await press("{Enter}");

    await waitFor(() => expect(document.activeElement).toBe(screen.getByLabelText("At what time")));
  });
});

describe("leaving a field's sheet", () => {
  it("closes when Tab leaves it, and lets the focus stay where it went", async () => {
    show();
    await open(/@ list/);

    await press("{Tab}{Tab}");

    await waitFor(() => expect(screen.queryByText("Trips")).toBeNull());
    expect(document.activeElement).toBe(chip(/☀/));
  });

  it("closes when Shift and Tab leave it", async () => {
    show();
    await open(/! /);

    await userEvent.tab({ shift: true });

    await waitFor(() => expect(chip(/! /).getAttribute("aria-expanded")).toBe("false"));
    expect(document.activeElement).toBe(chip(/! /));
  });

  it("closes when the focus goes into a page", async () => {
    show();
    await open(/! /);

    screen.getByTitle("the page").focus();

    await waitFor(() => expect(chip(/! /).getAttribute("aria-expanded")).toBe("false"));
    expect(document.activeElement).toBe(screen.getByTitle("the page"));
  });

  it.each([/@ list/, /☀/, /! /, /# tag/, /reminder/])(
    "hands the focus back to %s on Escape",
    async (name) => {
      show();
      await open(name);
      expect(document.activeElement).not.toBe(chip(name));

      await press("{Escape}");

      expect(chip(name).getAttribute("aria-expanded")).toBe("false");
      expect(document.activeElement).toBe(chip(name));
    },
  );

  it("hands the focus back when it is closed by a press outside", async () => {
    show();
    await open(/! /);

    await userEvent.click(document.querySelector("main .fixed") as Element);
    await new Promise((done) => setTimeout(done, 20));

    expect(chip(/! /).getAttribute("aria-expanded")).toBe("false");
    expect(document.activeElement).toBe(chip(/! /));
  });

  it("steps back from the end of a repeat to its row, and then to the chip", async () => {
    show({ repeat: { from: "due", each: { every: 1, unit: "week" } } });
    await open(/every week/);
    await press("{End}{ArrowUp}");
    expect(here()).toBe("Ends on…");

    await press("{Enter}");
    const hour = screen.getByLabelText("At what time");
    await waitFor(() => expect(document.activeElement).toBe(hour));
    await new Promise((done) => setTimeout(done, 20));
    expect(hour.isConnected).toBe(true);

    await press("{Escape}");
    expect(here()).toBe("Ends on…");
    await press("{Escape}");
    expect(document.activeElement).toBe(chip(/every week/));
  });

  it("lets a cadence be pressed while the end of the repeat is open", async () => {
    const onPatch = show({ repeat: { from: "due", each: { every: 1, unit: "week" } } });
    await open(/every week/);
    await press("{End}{ArrowUp}{Enter}");
    const monthly = screen.getByRole("menuitemradio", { name: "every month" });

    monthly.focus();
    await waitFor(() => expect(screen.queryByLabelText("At what time")).toBeNull());
    expect(monthly.isConnected).toBe(true);
    await userEvent.click(monthly);

    expect(onPatch).toHaveBeenCalledWith({
      repeat: { from: "due", each: { every: 1, unit: "month" } },
    });
  });

  it("closes both when the focus leaves the end of a repeat", async () => {
    show({ repeat: { from: "due", each: { every: 1, unit: "week" } } });
    await open(/every week/);
    await press("{End}{ArrowUp}{Enter}");

    chip(/# tag/).focus();

    await waitFor(() => expect(screen.queryByLabelText("At what time")).toBeNull());
    expect(chip(/every week/).getAttribute("aria-expanded")).toBe("false");
    expect(document.activeElement).toBe(chip(/# tag/));
  });
});

describe("what a field says it opens", () => {
  it.each([
    [/! /, "menu"],
    [/↻/, "menu"],
    [/@ list/, "dialog"],
    [/☀/, "dialog"],
    [/# tag/, "dialog"],
    [/reminder/, "dialog"],
  ])("%s opens a %s, and that is what comes", async (name, role) => {
    show();
    expect(chip(name).getAttribute("aria-haspopup")).toBe(role);

    await open(name);

    expect(screen.getByRole(role, { name: /./ })).toBeTruthy();
  });
});
