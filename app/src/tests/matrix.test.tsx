import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { List, Task } from "../core";
import Matrix from "../ui/Matrix";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) =>
    Promise.resolve(
      cmd === "icons"
        ? [
            ["home", "🏠"],
            ["work", "💼"],
          ]
        : null,
    ),
}));

const lists: List[] = [
  { id: "L1", name: "Work", icon: "work", archived: false, order: "a0" },
  { id: "L2", name: "Home", icon: "home", archived: false, order: "a1" },
];

const task = (
  id: string,
  title: string,
  priority: Task["priority"],
  list?: string,
  repeat?: Task["repeat"],
): Task => ({ id, title, status: "open", priority, order: id, list, repeat }) as Task;

const tasks: Task[] = [
  task("1", "close the quarter", "do", "L1"),
  task("2", "plan the Rust course", "decide", "L1"),
  task("3", "answer the supplier survey", "delegate", "L1"),
  task("4", "compare the tariffs again", "minor", "L2"),
  task("5", "quote the move", "unset", "L2"),
  task("6", "renew the passport", "unset", "L1"),
  task("7", "water the plants", "unset", "L2", { from: "due", each: { every: 1, unit: "week" } }),
];

const widen = (px: number) => {
  Object.defineProperty(window, "innerWidth", { value: px, configurable: true, writable: true });
};

const at = (extra: Partial<React.ComponentProps<typeof Matrix>> = {}) => (
  <Matrix
    tasks={tasks}
    counts={{}}
    lists={lists}
    beside={false}
    onPlace={vi.fn()}
    onOpen={vi.fn()}
    onSow={vi.fn()}
    onDiscardAll={vi.fn()}
    {...extra}
  />
);

const show = (extra: Partial<React.ComponentProps<typeof Matrix>> = {}) => render(at(extra));

const quadrant = (name: string) => screen.getByRole("group", { name });

const openTray = async () =>
  userEvent.click(await screen.findByRole("button", { name: /What is left to classify/ }));

const carried = () => {
  Element.prototype.setPointerCapture = () => {};
  Element.prototype.releasePointerCapture = () => {};
};

const drag = async (title: string, onto: HTMLElement) => {
  carried();
  const card = screen.getByRole("button", { name: title });
  document.elementFromPoint = () => onto;

  await act(async () => {
    fireEvent.pointerDown(card, { button: 0, pointerId: 1, clientX: 10, clientY: 10 });
  });
  await act(async () => {
    fireEvent.pointerMove(card, { pointerId: 1, clientX: 400, clientY: 300 });
  });
  await act(async () => {
    fireEvent.pointerMove(card, { pointerId: 1, clientX: 402, clientY: 302 });
    fireEvent.pointerUp(card, { pointerId: 1, clientX: 402, clientY: 302 });
    fireEvent.click(card, { detail: 1 });
  });
};

const tap = async (title: string) => {
  carried();
  const card = screen.getByRole("button", { name: title });
  document.elementFromPoint = () => card;

  await act(async () => {
    fireEvent.pointerDown(card, { button: 0, pointerId: 1, clientX: 10, clientY: 10 });
    fireEvent.pointerUp(card, { pointerId: 1, clientX: 11, clientY: 11 });
    fireEvent.click(card, { detail: 1 });
  });
};

describe("the matrix", () => {
  it("rings each task in the colour the list gives its priority", () => {
    show();
    const ringed = (title: string) =>
      screen.getByRole("button", { name: title }).firstElementChild?.className;

    expect(ringed("close the quarter")).toContain("border-urgent");
    expect(ringed("compare the tariffs again")).toContain("border-faint");
  });

  beforeEach(() => localStorage.clear());

  it("puts every task in the quadrant it was placed in", () => {
    widen(1500);
    show();

    expect(within(quadrant("Do")).getByText("close the quarter")).toBeTruthy();
    expect(within(quadrant("Schedule")).getByText("plan the Rust course")).toBeTruthy();
    expect(within(quadrant("Delegate")).getByText("answer the supplier survey")).toBeTruthy();
    expect(within(quadrant("Minor")).getByText("compare the tariffs again")).toBeTruthy();
  });

  it("keeps what nobody placed out of the four, in the tray", async () => {
    widen(1500);
    show();
    await openTray();

    const tray = screen.getByRole("complementary", { name: "Unclassified" });
    expect(within(tray).getByText("quote the move")).toBeTruthy();
    expect(within(tray).getByText("renew the passport")).toBeTruthy();
  });

  it("names both axes so the quadrants explain themselves", () => {
    widen(1500);
    show();

    for (const axis of ["Urgent", "Not urgent", "Important", "Not important"]) {
      expect(screen.getByText(axis)).toBeTruthy();
    }
  });

  it("places a task where it was dropped", async () => {
    widen(1500);
    const onPlace = vi.fn();
    show({ onPlace });
    await openTray();

    await drag("renew the passport", quadrant("Do"));

    expect(onPlace).toHaveBeenCalledWith("6", "do");
  });

  it("takes a task back to the tray when it is dropped there", async () => {
    widen(1500);
    const onPlace = vi.fn();
    show({ onPlace });

    await openTray();
    await drag("close the quarter", screen.getByRole("complementary", { name: "Unclassified" }));

    expect(onPlace).toHaveBeenCalledWith("1", "unset");
  });

  it("only offers to empty the quadrant that means it", async () => {
    widen(1500);
    const onDiscardAll = vi.fn();
    show({ onDiscardAll });

    expect(
      within(quadrant("Do")).queryByRole("button", { name: "I won't do any of them" }),
    ).toBeNull();
    await userEvent.click(
      within(quadrant("Minor")).getByRole("button", { name: "I won't do any of them" }),
    );

    expect(onDiscardAll).toHaveBeenCalledWith(["4"]);
  });

  it("does not offer to empty a quadrant it was only handed a part of", () => {
    widen(1500);
    show({ counts: { minor: 350 } });

    expect(
      within(quadrant("Minor")).queryByRole("button", { name: "I won't do any of them" }),
    ).toBeNull();
    expect(quadrant("Minor").textContent).toContain("350");
  });

  it("stays out of the way until it is asked for", async () => {
    widen(1500);
    show();
    expect(screen.queryByRole("complementary", { name: "Unclassified" })).toBeNull();

    await openTray();

    expect(screen.getByRole("complementary", { name: "Unclassified" })).toBeTruthy();
  });

  it("comes when it is asked for on a narrow window too", async () => {
    widen(1100);
    show();

    await openTray();

    expect(screen.getByRole("complementary", { name: "Unclassified" })).toBeTruthy();
  });

  it("narrows the tray to the lists asked for, and leaves the quadrants whole", async () => {
    widen(1500);
    show();
    await openTray();
    await userEvent.click(screen.getByRole("button", { name: /Only in/ }));
    await userEvent.click(await screen.findByRole("checkbox", { name: /Home/ }));

    const tray = screen.getByRole("complementary", { name: "Unclassified" });
    expect(within(tray).getByText("quote the move")).toBeTruthy();
    expect(within(tray).queryByText("renew the passport")).toBeNull();
    expect(within(quadrant("Do")).getByText("close the quarter")).toBeTruthy();
  });

  it("opens the task when it is clicked, without moving it", async () => {
    widen(1500);
    const onOpen = vi.fn();
    const onPlace = vi.fn();
    show({ onOpen, onPlace });

    await tap("close the quarter");

    expect(onOpen).toHaveBeenCalledTimes(1);
    expect(onOpen).toHaveBeenCalledWith(expect.objectContaining({ id: "1" }));
    expect(onPlace).not.toHaveBeenCalled();
  });

  it.each([
    ["Enter", "{Enter}"],
    ["Space", " "],
  ])("opens the task once with %s", async (_, key) => {
    widen(1500);
    const onOpen = vi.fn();
    show({ onOpen });

    screen.getByRole("button", { name: "close the quarter" }).focus();
    await userEvent.keyboard(key);

    expect(onOpen).toHaveBeenCalledTimes(1);
    expect(onOpen).toHaveBeenCalledWith(expect.objectContaining({ id: "1" }));
  });

  it("does not open the task it has just moved, yet still answers the keyboard after", async () => {
    widen(1500);
    const onOpen = vi.fn();
    const onPlace = vi.fn();
    show({ onOpen, onPlace });

    await drag("close the quarter", quadrant("Schedule"));
    expect(onPlace).toHaveBeenCalledWith("1", "decide");
    expect(onOpen).not.toHaveBeenCalled();

    screen.getByRole("button", { name: "close the quarter" }).focus();
    await userEvent.keyboard("{Enter}");
    expect(onOpen).toHaveBeenCalledTimes(1);
  });

  it("answers the first Enter after a drag that no click followed", async () => {
    widen(1500);
    const onOpen = vi.fn();
    show({ onOpen });
    carried();
    const card = screen.getByRole("button", { name: "close the quarter" });
    document.elementFromPoint = () => document.body;

    await act(async () => {
      fireEvent.pointerDown(card, { button: 0, pointerId: 1, clientX: 10, clientY: 10 });
    });
    await act(async () => {
      fireEvent.pointerMove(card, { pointerId: 1, clientX: 400, clientY: 300 });
    });
    await act(async () => {
      fireEvent.pointerUp(card, { pointerId: 1, clientX: 400, clientY: 300 });
    });
    card.focus();
    await userEvent.keyboard("{Enter}");

    expect(onOpen).toHaveBeenCalledTimes(1);
  });

  it("leaves a task where it was when it is dropped outside every zone", async () => {
    widen(1500);
    const onPlace = vi.fn();
    show({ onPlace });
    await openTray();
    Element.prototype.setPointerCapture = () => {};
    const card = screen.getByRole("button", { name: "renew the passport" });
    document.elementFromPoint = () => document.body;

    await act(async () => {
      fireEvent.pointerDown(card, { button: 0, pointerId: 1, clientX: 10, clientY: 10 });
    });
    await act(async () => {
      fireEvent.pointerMove(card, { pointerId: 1, clientX: 500, clientY: 500 });
      fireEvent.pointerUp(card, { pointerId: 1, clientX: 500, clientY: 500 });
    });

    expect(onPlace).not.toHaveBeenCalled();
  });

  it("does not place a task that never left its quadrant", async () => {
    widen(1500);
    const onPlace = vi.fn();
    show({ onPlace });

    await drag("close the quarter", quadrant("Do"));

    expect(onPlace).not.toHaveBeenCalled();
  });

  it("retires on its own when the window gets too narrow", async () => {
    widen(1500);
    show();
    await openTray();
    expect(screen.getByRole("complementary", { name: "Unclassified" })).toBeTruthy();

    await act(async () => {
      widen(1100);
      window.dispatchEvent(new Event("resize"));
    });

    expect(screen.queryByRole("complementary", { name: "Unclassified" })).toBeNull();
  });

  it("calls the quick capture with the quadrant whose plus was pressed", async () => {
    widen(1500);
    const onSow = vi.fn();
    show({ onSow });

    await userEvent.click(screen.getByRole("button", { name: "Add to Delegate" }));

    expect(onSow).toHaveBeenCalledWith("delegate");
  });

  it("offers no plus on the quadrant nobody adds to on purpose", () => {
    widen(1500);
    show();

    expect(screen.queryByRole("button", { name: "Add to Minor" })).toBeNull();
    expect(screen.getByRole("button", { name: "Add to Do" })).toBeTruthy();
  });

  it("asks the quick capture for something unclassified from the tray", async () => {
    widen(1500);
    const onSow = vi.fn();
    show({ onSow });
    await openTray();

    await userEvent.click(screen.getByRole("button", { name: "Add to Unclassified" }));

    expect(onSow).toHaveBeenCalledWith("unset");
  });

  it("opens the tray the way it was left last time", async () => {
    widen(1500);
    const first = show();
    await openTray();
    first.unmount();

    show();

    expect(screen.getByRole("complementary", { name: "Unclassified" })).toBeTruthy();
  });

  it("keeps the tray shut when that is how it was left", async () => {
    widen(1500);
    const first = show();
    await openTray();
    await userEvent.click(screen.getByRole("button", { name: "Close this column" }));
    first.unmount();

    show();

    expect(screen.queryByRole("complementary", { name: "Unclassified" })).toBeNull();
  });
});

describe("the tray while a task is open beside the quadrants", () => {
  beforeEach(() => localStorage.clear());

  it("takes it out of the way, and brings it back when the task is closed", async () => {
    widen(1500);
    const { rerender } = render(at());
    await openTray();

    rerender(at({ beside: true }));
    expect(screen.queryByRole("complementary", { name: "Unclassified" })).toBeNull();
    expect(screen.queryByRole("button", { name: /What is left to classify/ })).toBeNull();

    rerender(at());
    expect(screen.getByRole("complementary", { name: "Unclassified" })).toBeTruthy();
  });

  it("leaves it shut if it was shut before the task was opened", () => {
    widen(1500);
    const { rerender } = render(at());
    expect(screen.queryByRole("complementary", { name: "Unclassified" })).toBeNull();

    rerender(at({ beside: true }));
    rerender(at());

    expect(screen.queryByRole("complementary", { name: "Unclassified" })).toBeNull();
    expect(screen.getByRole("button", { name: /What is left to classify/ })).toBeTruthy();
  });
});

describe("what repeats", () => {
  beforeEach(() => localStorage.clear());

  it("stays out of the tray, and out of the count that offers it", async () => {
    widen(1500);
    show();

    const asking = await screen.findByRole("button", { name: /What is left to classify/ });
    expect(asking.textContent).toContain("2");

    await openTray();

    const tray = screen.getByRole("complementary", { name: "Unclassified" });
    expect(within(tray).queryByText("water the plants")).toBeNull();
    expect(within(tray).getByText("quote the move")).toBeTruthy();
  });
});

describe("what an agent says is done", () => {
  it("is told on the card, so this view does not stay quiet about it", () => {
    const spoken = {
      ...task("8", "subir el timeout de apigee", "do", "L1"),
      resolved: { at: "2026-08-06T18:40:00Z", by: "dev_agent", entry: "e1" },
    } as Task;

    show({ tasks: [...tasks, spoken] });

    expect(
      screen.getByRole("button", {
        name: "subir el timeout de apigee — An agent says this is done",
      }),
    ).toBeTruthy();
    expect(screen.getByRole("button", { name: "close the quarter" })).toBeTruthy();
  });
});
