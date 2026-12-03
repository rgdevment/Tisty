import { render, renderHook, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { List, Task, Whole } from "../core";
import { seeing } from "../desk";
import { t } from "../locales";
import { onlyKept, useWholesAlive } from "../only";
import { projects, SliceBar } from "../ui/Bars";
import Only, { said } from "../ui/Only";
import SideTasks from "../ui/SideTasks";
import { A_COLUMN, asView, type Chosen, nothing } from "../views";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));

const lists: List[] = [
  { id: "01A", name: "Trabajo", order: "a0" },
  { id: "01B", name: "Personal", order: "a1" },
];

const wholes: Record<string, Whole> = {
  "01W2": { title: "Zeta", open: 2, closed: 0, working: true },
  "01W1": { title: "Alfa", open: 1, closed: 1, working: true },
  "01W3": { title: "Shelved", open: 0, closed: 3 },
};

describe("the filter by project reaching the store", () => {
  it("asks for the wholes, in place of the lists", () => {
    expect(asView({ named: "tasks", slice: "all", wholes: ["01W1"], lists: ["01A"] })).toEqual({
      wholes: ["01W1"],
      most: A_COLUMN,
    });
  });

  it("keeps the slice beside the wholes", () => {
    expect(asView({ named: "tasks", slice: "today", wholes: ["01W1"] })).toEqual({
      window: "today",
      wholes: ["01W1"],
      most: A_COLUMN,
    });
  });

  it("asks for nothing extra when no whole is picked", () => {
    expect(asView({ named: "tasks", slice: "all", wholes: [] })).toEqual({ most: A_COLUMN });
  });
});

describe("seeing a task where it sits", () => {
  const one = (extra: Partial<Task>) => ({ id: "01T", title: "x", ...extra }) as Task;

  it("shows a part inside its project", () => {
    expect(seeing(one({ part_of: "01W1", list: "01A" }))).toEqual({
      named: "tasks",
      slice: "all",
      wholes: ["01W1"],
    });
  });

  it("shows a listed task in its list", () => {
    expect(seeing(one({ list: "01A" }))).toEqual({ named: "lists", list: "01A" });
  });

  it("shows a loose task among them all", () => {
    expect(seeing(one({}))).toEqual({ named: "tasks", slice: "all" });
  });
});

describe("an empty screen under a project", () => {
  it("talks as it does under a list", () => {
    const project = nothing({ named: "tasks", slice: "all", wholes: ["01W1"] }, false);

    expect(project).toBe(nothing({ named: "tasks", slice: "all", lists: ["01A"] }, false));
    expect(project).not.toBe(nothing({ named: "tasks", slice: "all" }, false));
  });
});

describe("what the project chip says", () => {
  const choices = [
    { id: "01W1", name: "Alfa" },
    { id: "01W2", name: "Zeta" },
  ];
  const words = { none: "onlyWhole", many: "wholesAre", clear: "onlyWholeClear" } as const;

  it("invites, names the one, counts the several", () => {
    expect(said(choices, [], words)).toBe(t("onlyWhole"));
    expect(said(choices, ["01W2"], words)).toBe("Zeta");
    expect(said(choices, ["01W1", "01W2"], words)).toBe("2 projects");
    expect(said(choices, ["01Z"], words)).toBe(t("onlyWhole"));
  });

  it("lists the working projects by title, plus the chosen ones even when closed", () => {
    expect(projects(wholes, []).map((one) => one.name)).toEqual(["Alfa", "Zeta"]);
    expect(projects(wholes, ["01W3"]).map((one) => one.name)).toEqual(["Alfa", "Shelved", "Zeta"]);
    expect(projects(undefined, [])).toEqual([]);
  });

  it("has no clear button beside it unless it has words for it", async () => {
    const changed = vi.fn();
    const { unmount } = render(<Only lists={choices} chosen={["01W1"]} onChange={changed} />);
    expect(screen.queryByRole("button", { name: t("wholeDrop") })).toBeNull();
    unmount();

    render(
      <Only
        lists={choices}
        chosen={["01W1"]}
        onChange={changed}
        words={{ ...words, drop: "wholeDrop" }}
      />,
    );
    await userEvent.click(screen.getByRole("button", { name: t("wholeDrop") }));
    expect(changed).toHaveBeenCalledWith([]);
  });

  it("shows no clear button while nothing is picked", () => {
    render(
      <Only
        lists={choices}
        chosen={[]}
        onChange={vi.fn()}
        words={{ ...words, drop: "wholeDrop" }}
      />,
    );
    expect(screen.queryByRole("button", { name: t("wholeDrop") })).toBeNull();
  });
});

describe("the slice bar with projects", () => {
  const counts = {
    tasks: 30,
    all: 60,
    "tasks^01W1": 2,
    "tasks^01W2": 3,
    "all^01W1": 4,
    "all^01W2": 1,
    "tasks@01A": 9,
    "said^01W1": 1,
  };

  const show = (chosen: Chosen, withWholes: Record<string, Whole> | undefined = wholes) => {
    const setChosen = vi.fn();
    render(
      <SliceBar
        chosen={chosen}
        counts={counts}
        lists={lists}
        wholes={withWholes}
        setChosen={setChosen}
        setSelected={vi.fn()}
      />,
    );
    return setChosen;
  };

  const pill = (word: string) => screen.getByRole("button", { name: new RegExp(`^${word}`) });
  const chip = () => screen.getByRole("button", { name: new RegExp(`^${t("onlyWhole")}`) });

  beforeEach(() => window.localStorage.clear());

  it("offers the project chip when there are working projects", () => {
    show({ named: "tasks", slice: "today" });

    expect(chip()).toBeTruthy();
  });

  it("keeps the chip out when no project is under way", () => {
    show({ named: "tasks", slice: "today" }, { "01W3": wholes["01W3"] });

    expect(screen.queryByRole("button", { name: new RegExp(`^${t("onlyWhole")}`) })).toBeNull();
  });

  it("counts with the project keys", () => {
    show({ named: "tasks", slice: "today", wholes: ["01W1", "01W2"] });

    expect(pill(t("today")).textContent).toBe(`${t("today")}5`);
    expect(pill(t("sliceAll")).textContent).toBe(`${t("sliceAll")}5`);
  });

  it("shows the waiting chip from the project counts", () => {
    show({ named: "tasks", slice: "today", wholes: ["01W1"] });

    expect(pill(t("agentBand")).textContent).toBe(`◆${t("agentBand")}1`);
  });

  it("keeps the project when a slice is picked", async () => {
    const setChosen = show({ named: "tasks", slice: "today", wholes: ["01W1"] });

    await userEvent.click(pill(t("sliceAll")));

    expect(setChosen).toHaveBeenCalledWith({
      named: "tasks",
      slice: "all",
      lists: undefined,
      wholes: ["01W1"],
    });
  });

  it("picks a project and lets go of the lists", async () => {
    const setChosen = show({ named: "tasks", slice: "today", lists: ["01A"] });

    await userEvent.click(chip());
    await userEvent.click(screen.getByRole("checkbox", { name: /Alfa/ }));

    const next = setChosen.mock.calls[0][0] as Chosen;
    expect(next.wholes).toEqual(["01W1"]);
    expect(next.lists).toBeUndefined();
    expect(next.named).toBe("tasks");
  });

  it("clears the project with the x and brings the kept lists back", async () => {
    window.localStorage.setItem("tisty.only", JSON.stringify(["01A", "01B"]));
    const setChosen = show({ named: "tasks", slice: "today", wholes: ["01W1"] });

    await userEvent.click(screen.getByRole("button", { name: t("wholeDrop") }));

    const next = setChosen.mock.calls[0][0] as Chosen;
    expect(next.wholes).toBeUndefined();
    expect(next.lists).toEqual(["01A", "01B"]);
  });

  it("drops the projects when lists are picked", async () => {
    const setChosen = show({ named: "tasks", slice: "today", wholes: ["01W1"] });

    await userEvent.click(screen.getByRole("button", { name: new RegExp(`^${t("onlyIn")}`) }));
    await userEvent.click(screen.getByRole("checkbox", { name: /Trabajo/ }));

    const next = setChosen.mock.calls[0][0] as Chosen;
    expect(next.lists).toEqual(["01A"]);
    expect(next.wholes).toBeUndefined();
    expect(window.localStorage.getItem("tisty.only")).toBe(JSON.stringify(["01A"]));
  });
});

describe("the lists kept aside", () => {
  beforeEach(() => window.localStorage.clear());

  it("read back the ones saved", () => {
    window.localStorage.setItem("tisty.only", JSON.stringify(["01A", 3, "01B"]));
    expect(onlyKept()).toEqual(["01A", "01B"]);
  });

  it("read as none when nothing, a non-list or garbage is saved", () => {
    expect(onlyKept()).toEqual([]);
    window.localStorage.setItem("tisty.only", "{}");
    expect(onlyKept()).toEqual([]);
    window.localStorage.setItem("tisty.only", "not json");
    expect(onlyKept()).toEqual([]);
  });
});

describe("a project that goes away", () => {
  const judged = (known: Record<string, Whole> | undefined, was: Chosen): Chosen => {
    const setChosen = vi.fn();
    renderHook(() => useWholesAlive(known, setChosen));
    const update = setChosen.mock.calls[0]?.[0] as ((was: Chosen) => Chosen) | undefined;
    return update ? update(was) : was;
  };

  it("leaves the filter when it is gone, keeping the others", () => {
    expect(judged(wholes, { named: "tasks", wholes: ["01W1", "01Z"] }).wholes).toEqual(["01W1"]);
  });

  it("clears the filter when none is left", () => {
    expect(judged(wholes, { named: "tasks", wholes: ["01Z"] }).wholes).toBeUndefined();
  });

  it("keeps the same choice while all are alive, none is chosen or nothing is known yet", () => {
    for (const was of [
      { named: "tasks", wholes: ["01W1"] },
      { named: "tasks" },
      { named: "tasks", wholes: [] },
    ] as Chosen[]) {
      expect(judged(wholes, was)).toBe(was);
    }
    const setChosen = vi.fn();
    renderHook(() => useWholesAlive(undefined, setChosen));
    expect(setChosen).not.toHaveBeenCalled();
  });

  it("waits for a fresh snapshot before judging a project chosen after the last one", () => {
    const setChosen = vi.fn();
    const { rerender } = renderHook(({ known }) => useWholesAlive(known, setChosen), {
      initialProps: { known: wholes },
    });
    setChosen.mockClear();
    rerender({ known: wholes });
    expect(setChosen).not.toHaveBeenCalled();
  });
});

describe("the everything tab", () => {
  const show = (chosen: Chosen) =>
    render(
      <SideTasks
        counts={{}}
        lists={[]}
        tags={[]}
        chosen={chosen}
        leaning="docs"
        onLean={vi.fn()}
        onChoose={vi.fn()}
        query=""
        onSearch={vi.fn()}
      />,
    );
  const tab = () => screen.getByRole("button", { name: t("allTasks") });

  it("is current on all the tasks", () => {
    show({ named: "tasks", slice: "all" });
    expect(tab().getAttribute("aria-current")).toBe("page");
  });

  it("is not current once a project narrows it", () => {
    show({ named: "tasks", slice: "all", wholes: ["01W1"] });
    expect(tab().getAttribute("aria-current")).toBeNull();
  });
});
