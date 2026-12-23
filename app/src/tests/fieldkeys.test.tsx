import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import type { Change, List, Task } from "../core";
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

const chip = (name: string) => screen.getByRole("button", { name });
const press = (keys: string) => userEvent.keyboard(keys);
const open = async (name: string) => {
  chip(name).focus();
  await press("{Enter}");
};
const here = () => document.activeElement?.textContent;
const field = () => screen.getByRole("textbox");

describe("walking a field's sheet with the keyboard", () => {
  it("opens the lists on the one the task is in", async () => {
    show({ list: "Work" });
    await open("list Work");

    expect(here()).toBe("Work");
    expect(document.activeElement?.getAttribute("aria-checked")).toBe("true");
  });

  it("opens on the first one when the task is in none", async () => {
    show();
    await open("list");

    expect(here()).toBe("Home");
  });

  it("opens the priorities and the cadences on the current one", async () => {
    show({ priority: "delegate", repeat: { from: "due", each: { every: 2, unit: "week" } } });

    await open("priority Delegate");
    expect(here()).toBe("Delegate");
    await press("{Escape}");

    await open("repeat every 2 weeks");
    expect(here()).toBe("every 2 weeks");
  });

  it("walks the choices, the new name among them, with the arrows, Home and End", async () => {
    show();
    await open("list");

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
    await open("list");

    await press("{ArrowDown}{Enter}");

    expect(onPatch.mock.calls).toEqual([[{ list: "Work" }]]);
    expect(document.activeElement).toBe(chip("list"));
  });

  it("leaves a field its letters, Home and End", async () => {
    show();
    await open("list");
    await press("{Tab}");

    await press("orts{Home}P{End}!");

    expect((field() as HTMLInputElement).value).toBe("Ports!");
    expect(document.activeElement).toBe(field());
  });

  it("starts the tags on what is typed and goes down to the ones offered", async () => {
    const onPatch = show();
    await open("tag");
    expect(document.activeElement).toBe(field());

    await press("gar{ArrowDown}{Enter}");

    expect(onPatch).toHaveBeenCalledWith({ addTag: "garden" });
  });

  it("leaves the hour its own arrows", async () => {
    show();
    await open("date");
    const hour = screen.getByLabelText("At what time");
    expect(document.activeElement).toBe(hour);

    await press("{ArrowDown}");

    expect(document.activeElement).toBe(hour);
  });

  it("walks the reminders offered", async () => {
    show({
      date: { at: "2099-08-11T10:00:00", tz: "UTC", floating: true, has_time: true },
    } as Partial<Task>);
    await open("reminder");
    const first = here();

    await press("{ArrowDown}");
    expect(here()).not.toBe(first);
    await press("{Home}");
    expect(here()).toBe(first);
  });

  it("keeps the focus inside when a reminder goes on to its calendar", async () => {
    show();
    await open("reminder");

    await press("{Enter}");

    await waitFor(() => expect(document.activeElement).toBe(screen.getByLabelText("At what time")));
  });
});

describe("leaving a field's sheet", () => {
  it("closes when Tab leaves it, and lets the focus stay where it went", async () => {
    show();
    await open("list");

    await press("{Tab}{Tab}");

    await waitFor(() => expect(screen.queryByText("Trips")).toBeNull());
    expect(document.activeElement).toBe(chip("date"));
  });

  it("closes when Shift and Tab leave it", async () => {
    show();
    await open("priority");

    await userEvent.tab({ shift: true });

    await waitFor(() => expect(chip("priority").getAttribute("aria-expanded")).toBe("false"));
    expect(document.activeElement).toBe(chip("priority"));
  });

  it("closes when the focus goes into a page", async () => {
    show();
    await open("priority");

    screen.getByTitle("the page").focus();

    await waitFor(() => expect(chip("priority").getAttribute("aria-expanded")).toBe("false"));
    expect(document.activeElement).toBe(screen.getByTitle("the page"));
  });

  it.each(["list", "date", "priority", "tag", "reminder"])(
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
    await open("priority");

    await userEvent.click(document.querySelector("main .fixed") as Element);
    await new Promise((done) => setTimeout(done, 20));

    expect(chip("priority").getAttribute("aria-expanded")).toBe("false");
    expect(document.activeElement).toBe(chip("priority"));
  });

  it("steps back from the end of a repeat to its row, and then to the field", async () => {
    show({ repeat: { from: "due", each: { every: 1, unit: "week" } } });
    await open("repeat every week");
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
    expect(document.activeElement).toBe(chip("repeat every week"));
  });

  it("lets a cadence be pressed while the end of the repeat is open", async () => {
    const onPatch = show({ repeat: { from: "due", each: { every: 1, unit: "week" } } });
    await open("repeat every week");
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
    await open("repeat every week");
    await press("{End}{ArrowUp}{Enter}");

    chip("tag").focus();

    await waitFor(() => expect(screen.queryByLabelText("At what time")).toBeNull());
    expect(chip("repeat every week").getAttribute("aria-expanded")).toBe("false");
    expect(document.activeElement).toBe(chip("tag"));
  });
});

describe("what a field says it opens", () => {
  it.each([
    ["priority", "menu"],
    ["repeat", "menu"],
    ["list", "dialog"],
    ["date", "dialog"],
    ["tag", "dialog"],
    ["reminder", "dialog"],
  ])("%s opens a %s, and that is what comes", async (name, role) => {
    show();
    expect(chip(name).getAttribute("aria-haspopup")).toBe(role);

    await open(name);

    expect(screen.getByRole(role, { name: /./ })).toBeTruthy();
  });
});

const patched = (one: Task, change: Change): Task => {
  if ("inbox" in change) return { ...one, list: undefined };
  return { ...one, ...change } as Task;
};

type Arrival = "at once" | "later";

function Living({ start, arrives }: { start: Partial<Task>; arrives: Arrival }) {
  const [one, setOne] = useState(() => task(start));
  const patch = (change: Change) => setOne((now) => patched(now, change));
  return (
    <Fields
      task={one}
      lists={lists}
      known={[]}
      onPatch={
        arrives === "at once"
          ? patch
          : async (change) => {
              await new Promise((done) => setTimeout(done));
              patch(change);
            }
      }
    />
  );
}

describe.each<Arrival>(["at once", "later"])("a field whose new value arrives %s", (arrives) => {
  it.each([
    ["list", {}, "list", "{Enter}", "list Home"],
    ["list", { list: "Work" }, "list Work", "{Home}{Enter}", "list"],
    ["priority", {}, "priority", "{Enter}", "priority Do"],
    ["priority", { priority: "do" }, "priority Do", "{End}{Enter}", "priority"],
  ] as const)("keeps the focus on the %s from %o", async (slot, start, from, keys, to) => {
    render(<Living start={start as Partial<Task>} arrives={arrives} />);
    const before = chip(from);
    await open(from);

    await press(keys);

    await waitFor(() => expect(before.isConnected).toBe(false));
    expect(document.activeElement).toBe(chip(to));
    expect(document.activeElement?.getAttribute("data-slot")).toBe(slot);
  });

  it("puts the focus on the repeat once its last day is picked", async () => {
    render(
      <Living
        start={{ repeat: { from: "due", each: { every: 1, unit: "week" } } }}
        arrives={arrives}
      />,
    );
    await open("repeat every week");
    await press("{End}{ArrowUp}{Enter}");
    const ending = within(screen.getByRole("dialog", { name: "Ends on…" }));

    ending.getByRole("button", { name: "Today" }).focus();
    await press("{Enter}");
    ending.getByRole("button", { name: "Ends on…" }).focus();
    await press("{Enter}");

    const repeat = await screen.findByRole("button", { name: /^repeat every week until / });
    await waitFor(() => expect(document.activeElement).toBe(repeat));
    expect(screen.queryByRole("dialog")).toBeNull();
  });
});

describe("the focus when a task changes on its own", () => {
  const changing = () => {
    const fields = (extra: Partial<Task>) => (
      <>
        <Fields task={task(extra)} lists={lists} known={[]} onPatch={vi.fn()} />
        <input aria-label="elsewhere" />
      </>
    );
    const { rerender } = render(fields({}));
    return () => rerender(fields({ list: "Work" }));
  };

  it("leaves the focus where it went once it left the fields", () => {
    const change = changing();
    act(() => chip("list").focus());
    const elsewhere = screen.getByLabelText("elsewhere");
    act(() => elsewhere.focus());

    change();

    expect(document.activeElement).toBe(elsewhere);
  });

  it("does not take the focus back after it was let go", () => {
    const change = changing();
    act(() => chip("list").focus());
    act(() => chip("list").blur());

    change();

    expect(document.activeElement).toBe(document.body);
  });
});
