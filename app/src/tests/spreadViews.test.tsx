import { fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import type { List, Task } from "../core";
import { fill, perCount, t } from "../locales";
import { capital, dayNumber, daysOn, longName, wholeDay } from "../spreadDays";
import Spread, { spreadView } from "../ui/Spread";

const MONDAY = "2026-09-07";
const day = (n: number) => daysOn(MONDAY, n);

beforeAll(() => {
  document.elementFromPoint = () => null;
  if (!Element.prototype.setPointerCapture) {
    Element.prototype.setPointerCapture = vi.fn();
    Element.prototype.releasePointerCapture = vi.fn();
  }
});

beforeEach(() => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  vi.setSystemTime(new Date(2026, 8, 7, 9, 0, 0));
  spreadView.put({ view: "week" });
});

afterEach(() => {
  vi.useRealTimers();
});

const made = (id: string, title: string, on?: string, clock = ""): Task =>
  ({
    id,
    title,
    status: "open",
    priority: "unset",
    order: "a0",
    steps: [],
    log: [],
    volume: {},
    ...(on === undefined
      ? {}
      : {
          date: {
            at: `${on}T${clock || "00:00:00"}`,
            tz: "America/Santiago",
            floating: true,
            has_time: clock !== "",
          },
        }),
  }) as unknown as Task;

const shown = (tasks: Task[], lists: List[] = []) => {
  const onPlace = vi.fn();
  const onOpen = vi.fn();
  const onCarrying = vi.fn();
  const drawn = (now: Task[]) => (
    <Spread
      tasks={now}
      counts={{}}
      lists={lists}
      onPlace={onPlace}
      onOpen={onOpen}
      onCarrying={onCarrying}
    />
  );
  const view = render(drawn(tasks));
  return { onPlace, onOpen, back: (now: Task[]) => view.rerender(drawn(now)), view };
};

const spot = (key: string) => document.querySelector<HTMLElement>(`[data-day="${key}"]`);
const card = (title: string) => screen.getByText(title).closest("button") as HTMLButtonElement;
const press = (name: string) => fireEvent.click(screen.getByRole("button", { name }));
const alt = (title: string, key: string) => fireEvent.keyDown(card(title), { key, altKey: true });
const said = () => screen.getByRole("status").textContent;

const lift = (title: string) => {
  fireEvent.pointerDown(card(title), { button: 0, clientX: 0, clientY: 0 });
  fireEvent.pointerMove(window, { clientX: 80, clientY: 80 });
};

const release = (onto: () => Element | null) => {
  const was = document.elementFromPoint;
  document.elementFromPoint = () => onto() as Element;
  fireEvent.pointerMove(window, { clientX: 90, clientY: 90 });
  fireEvent.pointerUp(window, { clientX: 90, clientY: 90 });
  document.elementFromPoint = was;
};

describe("the week", () => {
  it("names a few of next week's tasks at the foot and leads to it for the rest", () => {
    shown(["Uno", "Dos", "Tres", "Cuatro"].map((title, n) => made(title, title, day(7 + n))));

    expect(screen.getByText("Dos")).toBeTruthy();
    expect(screen.queryByText("Tres")).toBeNull();
    press(perCount("spreadMore", 2));

    expect(spot(day(7))?.textContent).toContain("Uno");
    expect(spot(day(10))?.textContent).toContain("Cuatro");
  });

  it("names once at the foot a task with both its date and its deadline next week", () => {
    const owed = {
      ...made("01A", "Informe", day(7)),
      deadline: { at: `${day(9)}T00:00:00`, tz: "UTC", floating: true, has_time: false },
    } as unknown as Task;
    shown([owed, made("01B", "Feria", day(10))]);

    expect(screen.getAllByText("Informe")).toHaveLength(1);
    expect(screen.getByText("Feria")).toBeTruthy();
  });

  it("lays out next week's seven days while you carry, and takes a drop there", () => {
    const { onPlace } = shown([made("01A", "Sin fecha")]);
    expect(spot(day(9))).toBeNull();

    lift("Sin fecha");
    for (let n = 7; n < 14; n += 1) expect(spot(day(n))).toBeTruthy();
    release(() => spot(day(9)));

    expect(onPlace).toHaveBeenCalledWith("01A", day(9));
    expect(spot(day(9))).toBeNull();
  });

  it("finishes a carry even if the card is redrawn elsewhere halfway", () => {
    const { onPlace, back } = shown([made("01A", "Kermés", day(1))]);
    const first = card("Kermés");

    lift("Kermés");
    back([made("01A", "Kermés", day(8))]);
    expect(first.isConnected).toBe(false);
    release(() => spot(day(3)));

    expect(onPlace).toHaveBeenCalledWith("01A", day(3));
  });

  it("leaves the task where it was when you press Escape mid-carry", () => {
    const { onPlace, onOpen } = shown([made("01A", "Kermés", day(1))]);
    const outside = vi.fn();
    window.addEventListener("keydown", outside);

    lift("Kermés");
    fireEvent.keyDown(document.body, { key: "Escape" });
    expect(card("Kermés").className).not.toContain("cursor-grabbing");
    release(() => spot(day(3)));
    fireEvent.click(card("Kermés"));
    window.removeEventListener("keydown", outside);

    expect(onPlace).not.toHaveBeenCalled();
    expect(onOpen).not.toHaveBeenCalled();
    expect(outside).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    fireEvent.click(card("Kermés"));
    expect(onOpen).toHaveBeenCalledTimes(1);
  });

  it("leaves Escape to the rest of the window when nothing is carried", () => {
    shown([made("01A", "Kermés", day(1))]);
    const outside = vi.fn();
    window.addEventListener("keydown", outside);

    fireEvent.pointerDown(card("Kermés"), { button: 0, clientX: 0, clientY: 0 });
    fireEvent.keyDown(document.body, { key: "Escape" });
    window.removeEventListener("keydown", outside);

    expect(outside).toHaveBeenCalledTimes(1);
  });

  it("parts the hour from the title, so a narrow column breaks between them", () => {
    shown([made("01A", "Cena", day(1), "21:00:00")]);

    expect(card("Cena").textContent).toMatch(/\d.* Cena$/);
  });

  it("keeps the hour of a task it moves, by drag or by keyboard", () => {
    const { onPlace } = shown([made("01A", "Kermés", day(1), "11:30:00")]);

    alt("Kermés", "ArrowRight");
    expect(onPlace).toHaveBeenLastCalledWith("01A", `${day(2)}T11:30:00`);

    lift("Kermés");
    release(() => spot(day(4)));
    expect(onPlace).toHaveBeenLastCalledWith("01A", `${day(4)}T11:30:00`);
  });
});

describe("the agenda", () => {
  const agenda = () => press(t("spreadAgenda"));
  const through = () =>
    capital(
      fill(
        "spreadThrough",
        `${longName(day(1))} ${dayNumber(day(1))}`,
        `${longName(day(3))} ${dayNumber(day(3))}`,
      ),
    );

  it("joins free days in one line, parts them while you carry, and takes a drop on one", () => {
    const { onPlace } = shown([made("01A", "Kermés", day(4)), made("01B", "Sin fecha")]);
    agenda();

    expect(screen.getByText(through())).toBeTruthy();
    expect(spot(day(2))).toBeNull();

    lift("Sin fecha");
    for (const n of [1, 2, 3]) expect(spot(day(n))).toBeTruthy();
    release(() => spot(day(2)));

    expect(onPlace).toHaveBeenCalledWith("01B", day(2));
    expect(spot(day(2))).toBeNull();
  });

  it("says which list each task is in", () => {
    shown(
      [{ ...made("01A", "Kermés", day(4)), list: "L1" } as Task],
      [{ id: "L1", name: "Colegio" } as unknown as List],
    );
    agenda();

    expect(card("Kermés").textContent).toContain("Colegio");
  });
});

describe("the way back to today", () => {
  it("brings today's row into view in an agenda scrolled away", () => {
    shown([]);
    press(t("spreadAgenda"));
    const seen = vi.fn();
    const row = spot(MONDAY) as HTMLElement;
    row.scrollIntoView = seen;

    press(t("spreadNow"));

    expect(seen).toHaveBeenCalled();
  });
});

describe("what was left on earlier days", () => {
  it("counts a task once, though its date and its deadline have both gone", () => {
    const owed = {
      ...made("01A", "Informe", day(-5)),
      deadline: { at: `${day(-3)}T00:00:00`, tz: "UTC", floating: true, has_time: false },
    } as unknown as Task;
    shown([owed]);

    expect(screen.getByRole("button", { name: perCount("spreadEarlier", 1) })).toBeTruthy();
  });
});

describe("a click right after a carry", () => {
  it("opens the next task, even when it comes with no press before it", () => {
    const { onOpen } = shown([made("01A", "Uno", day(1)), made("01B", "Dos", day(2))]);
    lift("Uno");
    release(() => spot(day(4)));
    vi.advanceTimersByTime(1);

    fireEvent.click(card("Dos"));

    expect(onOpen).toHaveBeenCalledWith(expect.objectContaining({ id: "01B" }));
  });
});

describe("the month", () => {
  const month = () => press(t("spreadMoon"));

  it("takes a drop on a cell and opens a task you press", () => {
    const { onPlace, onOpen } = shown([made("01A", "Kermés", day(1))]);
    month();

    fireEvent.click(card("Kermés"));
    expect(onOpen).toHaveBeenCalledWith(expect.objectContaining({ id: "01A" }));

    lift("Kermés");
    release(() => spot(day(17)));
    expect(onPlace).toHaveBeenCalledWith("01A", day(17));
  });

  it("draws and focuses a task moved onto a day too full to show it", () => {
    const full = ["Uno", "Dos", "Tres"].map((title) => made(title, title, day(3)));
    const { back } = shown([...full, made("01Z", "Kermés", day(2))]);
    month();

    alt("Kermés", "ArrowRight");
    back([...full, made("01Z", "Kermés", day(3))]);

    expect(spot(day(3))?.contains(card("Kermés"))).toBe(true);
    expect(document.activeElement).toBe(card("Kermés"));
  });
});

describe("the view you chose", () => {
  it("is the one you find when you come back", () => {
    const { view } = shown([]);
    press(t("spreadAgenda"));
    view.unmount();

    shown([]);

    expect(
      screen.getByRole("button", { name: t("spreadAgenda") }).getAttribute("aria-pressed"),
    ).toBe("true");
    expect(localStorage.getItem("tisty.spread")).toBe('{"view":"agenda"}');
  });

  it.each(["{not json", '{"view":"river"}', "null"])(
    "falls back to the week on %s",
    async (kept) => {
      localStorage.setItem("tisty.spread", kept);
      vi.resetModules();

      const fresh = await import("../ui/Spread");

      expect(fresh.spreadView.current().view).toBe("week");
    },
  );
});

describe("dealing from the keyboard", () => {
  it.each([
    ["ArrowLeft", 1],
    ["ArrowRight", 3],
    ["ArrowUp", -5],
    ["ArrowDown", 9],
  ])("moves with Alt and %s", (key, to) => {
    const { onPlace } = shown([made("01A", "Kermés", day(2))]);

    alt("Kermés", key);

    expect(onPlace).toHaveBeenCalledWith("01A", day(to));
  });

  it("takes the day away with Alt and Delete", () => {
    const { onPlace } = shown([made("01A", "Kermés", day(2))]);

    alt("Kermés", "Delete");

    expect(onPlace).toHaveBeenCalledWith("01A", null);
  });

  it("deals today to what waits in the tray", () => {
    vi.setSystemTime(new Date(2026, 8, 9, 9, 0, 0));
    const { onPlace } = shown([made("01A", "Sin fecha")]);

    alt("Sin fecha", "ArrowRight");

    expect(onPlace).toHaveBeenCalledWith("01A", day(2));
  });

  it("says the move and follows the task only once it comes back with its new day", () => {
    const { back } = shown([made("01A", "Kermés", day(2))]);

    alt("Kermés", "ArrowDown");
    expect(said()).toBe("");
    back([made("01A", "Kermés", day(9))]);

    expect(said()).toBe(fill("spreadMoved", "Kermés", wholeDay(day(9))));
    expect(spot(day(9))?.contains(document.activeElement)).toBe(true);
    expect(document.activeElement).toBe(card("Kermés"));
  });

  it("says a task lost its day and keeps the focus on it in the tray", () => {
    const { back } = shown([made("01A", "Kermés", day(2))]);

    alt("Kermés", "Delete");
    back([made("01A", "Kermés")]);

    expect(said()).toBe(fill("spreadMovedOff", "Kermés"));
    expect(document.activeElement).toBe(card("Kermés"));
  });

  it("counts a second press from the day the task is already going to", () => {
    const { onPlace, back } = shown([made("01A", "Kermés", day(2))]);

    alt("Kermés", "ArrowRight");
    alt("Kermés", "ArrowRight");
    expect(onPlace).toHaveBeenLastCalledWith("01A", day(4));
    back([made("01A", "Kermés", day(3))]);
    expect(said()).toBe("");
    back([made("01A", "Kermés", day(4))]);

    expect(said()).toBe(fill("spreadMoved", "Kermés", wholeDay(day(4))));
    expect(document.activeElement).toBe(card("Kermés"));
  });

  it("waits through an unrelated refresh for the task to come back with its new day", () => {
    const { back } = shown([made("01A", "Kermés", day(2))]);

    alt("Kermés", "ArrowRight");
    back([made("01A", "Kermés", day(2)), made("01B", "Feria", day(4))]);
    expect(said()).toBe("");
    back([made("01A", "Kermés", day(3)), made("01B", "Feria", day(4))]);

    expect(said()).toBe(fill("spreadMoved", "Kermés", wholeDay(day(3))));
    expect(document.activeElement).toBe(card("Kermés"));
  });

  it.each([
    ["the new day arrives past the four seconds", 4001, day(3)],
    ["it comes back on some other day", 0, day(5)],
  ])("says nothing and takes no focus when %s", (_, later, to) => {
    const { back } = shown([made("01A", "Kermés", day(2))]);

    alt("Kermés", "ArrowRight");
    back([made("01A", "Kermés", day(2))]);
    expect(said()).toBe("");
    vi.advanceTimersByTime(later);
    back([made("01A", "Kermés", to)]);

    expect(said()).toBe("");
    expect(document.activeElement).toBe(document.body);
  });

  it.each([
    ["its own day when it has one", day(1), day(2)],
    ["the day it is owed when that is all it has", undefined, day(5)],
  ])("counts from %s", (_, on, to) => {
    const owed = {
      ...made("01A", "Informe", on),
      deadline: { at: `${day(4)}T00:00:00`, has_time: false },
    } as unknown as Task;
    const { onPlace } = shown([owed]);
    const drawnOnDeadline = spot(day(4))?.querySelector("button") as HTMLElement;

    fireEvent.keyDown(drawnOnDeadline, { key: "ArrowRight", altKey: true });

    expect(onPlace).toHaveBeenCalledWith("01A", to);
  });
});

describe("the week left when a task covers the days", () => {
  it("is where the spread comes back to", () => {
    const onLeft = vi.fn();
    const spread = (left: string | null) => (
      <Spread
        tasks={[]}
        counts={{}}
        left={left}
        onLeft={onLeft}
        onPlace={vi.fn()}
        onOpen={vi.fn()}
      />
    );
    const first = render(spread(null));

    press(t("spreadWeekOn"));
    expect(onLeft).toHaveBeenLastCalledWith(day(7));
    first.unmount();
    render(spread(day(7)));

    expect(spot(day(7))).not.toBeNull();
    expect(spot(day(0))).toBeNull();
    press(t("spreadNow"));
    expect(onLeft).toHaveBeenLastCalledWith(null);
  });
});
