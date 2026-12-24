import { act } from "react";
import type { SheetChangedArgs } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const bridge = vi.hoisted(() => ({ hello: vi.fn(), hear: vi.fn(), call: vi.fn(), open: vi.fn() }));
vi.mock("../src/bridge", () => ({
  ...bridge,
  Refused: class Refused extends Error {},
}));

import { Refused } from "../src/bridge";
import { PAUSE_MS } from "../src/keeping";
import { start } from "../src/sheet";
import { SENT_FOR_MS } from "../src/useSent";

const HEAD = "# Ideas\n\n";
const idea = (heading: string, text: string) => `> [!IDEA] ${heading}\n> ${text}\n`;
const BREAD = idea("2026-12-20 09:30 · teal", "Bread");
const MILK = idea("2026-12-21 09:30 · coral", "Milk");
const doc = (id: string, over: object = {}) => ({
  id,
  title: id,
  pageOf: null,
  changedAt: null,
  locked: false,
  archived: false,
  ...over,
});

let kept: string;
let marks: object[];
let docs: object[];
let cut: boolean;
let refuse: Record<string, string | undefined>;
let stays: boolean;
let permissions: string[];
let asking: number;
let mostAsking: number;
let calls: { method: string; args: Record<string, unknown> }[];

const asked = (method: string) => calls.filter((one) => one.method === method);
const heard = (method: string) =>
  bridge.hear.mock.calls.find(([one]) => one === method)?.[1] as (said: unknown) => unknown;
const told = (over: Partial<SheetChangedArgs> = {}): SheetChangedArgs => ({
  doc: "sheet",
  title: "Ideas",
  pageOfTitle: null,
  today: "2026-12-22",
  writable: true,
  ...over,
});
const look = (over: object = {}) => ({
  theme: { ink: "#111" },
  hues: { teal: "#0a8" },
  urgent: "#c00",
  lift: "none",
  dark: false,
  language: "en",
  ...over,
});
const rest = (ms = 0) => act(() => vi.advanceTimersByTimeAsync(ms));
const words = () =>
  [...document.querySelectorAll<HTMLElement>(".wall .words")].map(
    (one) => (one as HTMLTextAreaElement).value ?? one.textContent,
  );
const note = (said: string) =>
  [...document.querySelectorAll<HTMLElement>(".sticky")].find((one) =>
    (one.querySelector("textarea")?.value ?? one.textContent)?.includes(said),
  ) as HTMLElement;
const button = (name: string, within: ParentNode = document) =>
  [...within.querySelectorAll("button")].find(
    (one) => one.getAttribute("aria-label") === name || one.textContent?.trim() === name,
  ) as HTMLButtonElement;
const press = async (one: HTMLElement) => {
  await act(async () => one.click());
  await rest();
};
const type = async (box: HTMLTextAreaElement | HTMLInputElement, said: string) => {
  const proto = Object.getPrototypeOf(box);
  await act(async () => {
    Object.getOwnPropertyDescriptor(proto, "value")?.set?.call(box, said);
    box.dispatchEvent(new Event("input", { bubbles: true }));
  });
};
const started = async (sheet = told()) => {
  bridge.hello.mockResolvedValue({ look: look(), sheet, permissions });
  const into = document.createElement("div");
  document.body.append(into);
  await act(async () => start(into));
  await rest();
};

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.useFakeTimers();
  HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
    this.open = true;
  };
  kept = `${HEAD}${BREAD}\n${MILK}`;
  marks = [];
  docs = [];
  cut = false;
  refuse = {};
  stays = false;
  permissions = ["tasks.read"];
  asking = 0;
  mostAsking = 0;
  calls = [];
  for (const one of Object.values(bridge)) one.mockReset();
  bridge.open.mockResolvedValue(undefined);
  bridge.call.mockImplementation(async (method: string, args: Record<string, unknown>) => {
    calls.push({ method, args });
    const why = refuse[method];
    if (why) throw new Refused(why);
    if (method === "tasks.get") {
      asking += 1;
      mostAsking = Math.max(mostAsking, asking);
      await Promise.resolve();
      asking -= 1;
      return { id: args.id, title: "Buy milk" };
    }
    const print = `print of ${kept}`;
    if (method === "docs.get")
      return { id: "sheet", title: "Ideas", print, body: { text: kept, cut }, ideasFlagged: marks };
    if (method === "docs.list")
      return args.after
        ? { items: docs.slice(1), next: null }
        : { items: docs.slice(0, 1), next: "1" };
    if (method === "docs.update") {
      if (args.print !== print) throw new Refused("changed");
      kept = args.text as string;
      return { id: "sheet", print: `print of ${kept}` };
    }
    if (method === "docs.moveEntry") {
      if (!stays) kept = kept.replace(new RegExp(`> \\[!IDEA\\] ${args.heading}\\n> .*\\n`), "");
      return { id: "made", removed: !stays, title: args.kind === "task" ? "Buy milk" : null };
    }
    if (method === "docs.unflag") marks = [];
    return null;
  });
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  document.body.replaceChildren();
});

describe("the wall of ideas", () => {
  it.each([
    ["newest", 0, ["New words", "Twin"]],
    ["oldest", 1, ["Twin", "New words"]],
  ])("changes only the %s of two that say the same", async (_which, at, shown) => {
    const twin = idea("2026-12-20 09:30 · teal", "Twin");
    kept = `${HEAD}${twin}\n${twin}`;
    await started();
    const box = document.querySelectorAll<HTMLTextAreaElement>(".wall textarea")[at];

    for (const said of ["N", "Ne", "New words"]) await type(box, said);
    await rest(PAUSE_MS);

    expect(words()).toEqual(shown);
    const written = shown.map((one) => twin.replace("Twin", one)).reverse();
    expect(kept).toBe(HEAD + written.join("\n"));
  });

  describe("the second of two that say the same", () => {
    const heading = "2026-12-20 09:30 · teal";
    const twin = idea(heading, "Twin");
    const second = () =>
      [...document.querySelectorAll<HTMLElement>(".sticky")].filter((one) =>
        one.querySelector("textarea")?.value.includes("Twin"),
      )[0];

    beforeEach(() => {
      kept = `${HEAD}${twin}\n${MILK}\n${twin}`;
    });

    it("is the one removed", async () => {
      await started();
      await press(button("Remove this idea", second()));
      await rest(PAUSE_MS);

      expect(kept).toBe(`${HEAD}${twin}\n${MILK}`);
    });

    it("is the one moved, and the first stays where it was", async () => {
      await started();
      await act(async () => {
        second().dispatchEvent(
          new KeyboardEvent("keydown", { key: "ArrowDown", altKey: true, bubbles: true }),
        );
      });
      await rest(PAUSE_MS);

      expect(words()).toEqual(["Milk", "Twin", "Twin"]);
      expect(kept).toBe(`${HEAD}${twin}\n${twin}\n${MILK}`);
    });

    it("is the only one removed when both are marked", async () => {
      const mark = { at: "2026-12-22T10:00", via: "Robin", said: "", reason: "obsolete" };
      marks = [{ heading, text: "Twin", mark }];
      await started();
      await press(button("Delete it", second()));

      expect(kept).toBe(`${HEAD}${twin}\n${MILK}`);
    });

    it("becomes one task, and the other is still an idea", async () => {
      await started();
      await press(button("Turn into a task", second()));

      expect(asked("docs.moveEntry")).toHaveLength(1);
      expect(words().filter((one) => one === "Twin")).toHaveLength(1);
      expect(words()).toContain("Milk");
    });
  });

  it("does not touch another idea when the words pass through what it says", async () => {
    const at = "2026-12-20 09:30 · teal";
    kept = `${HEAD}${idea(at, "Buy")}\n${idea(at, "Bu")}`;
    await started();
    const box = document.querySelectorAll<HTMLTextAreaElement>(".wall textarea")[0];

    for (const said of ["Buy", "Buy b", "Buy bread"]) await type(box, said);
    await rest(PAUSE_MS);

    expect(kept).toBe(`${HEAD}${idea(at, "Buy")}\n${idea(at, "Buy bread")}`);
  });

  it("shows the newest first, with Tisty's colours", async () => {
    await started();
    expect(words()).toEqual(["Milk", "Bread"]);
    expect(document.documentElement.style.getPropertyValue("--tisty-teal")).toBe("#0a8");
    await act(async () => heard("look.changed")(look({ dark: true, language: "es" })));
    expect(document.documentElement.dataset.theme).toBe("dark");
    expect(document.documentElement.style.colorScheme).toBe("dark");
    expect(button("Nueva idea")).toBeDefined();
  });

  it("holds some with a pin, each painted on its own", async () => {
    const all = Array.from({ length: 24 }, (_, at) =>
      idea(`2026-12-20 09:${10 + at}`, `Idea ${at}`),
    );
    kept = `${HEAD}${all.join("\n")}`;
    await started();
    const caps = [...document.querySelectorAll(".pin radialGradient")].map((one) => one.id);
    expect(caps.length).toBeGreaterThan(1);
    expect(new Set(caps).size).toBe(caps.length);
    expect(document.querySelectorAll(".pin, .hold")).toHaveLength(24);
  });

  it("says so when there are none", async () => {
    kept = HEAD;
    await started();
    expect(document.querySelector(".none")?.textContent).toContain("No ideas yet");
  });

  it("draws nothing without a document", async () => {
    await started(told({ doc: null }));
    expect(document.querySelector("main")).toBeNull();
  });

  it("writes what is typed after a pause, and keeps it held meanwhile", async () => {
    await started();
    await type(note("Bread").querySelector("textarea") as HTMLTextAreaElement, "Rye bread");
    expect(asked("sheet.hold").at(-1)?.args.text).toContain("Rye bread");
    expect(asked("docs.update")).toHaveLength(0);
    await rest(PAUSE_MS);
    expect(kept).toContain("> Rye bread");
  });

  it("adds one, gives it the cursor, and drops it when it is left empty", async () => {
    await started();
    await press(button("New idea"));
    expect(words()).toEqual(["", "Milk", "Bread"]);
    const box = document.querySelector("textarea") as HTMLTextAreaElement;
    expect(document.activeElement).toBe(box);
    await act(async () => box.blur());
    expect(words()).toEqual(["Milk", "Bread"]);
  });

  it("gives a new one the cursor though its heading is the one of an older idea", async () => {
    vi.setSystemTime(new Date(2026, 11, 20, 9, 30));
    vi.spyOn(Math, "random").mockReturnValue(6 / 12);
    await started();
    await press(button("New idea"));
    expect(words()).toEqual(["", "Milk", "Bread"]);
    expect(document.activeElement).toBe(document.querySelector("textarea"));
    vi.restoreAllMocks();
  });

  it("says why when the sheet could not be read, and shows it once it can", async () => {
    refuse["docs.get"] = "busy";
    await started();
    expect(document.querySelector('[role="alert"]')?.textContent).toContain("Something else");
    refuse["docs.get"] = "odd";
    await act(async () => heard("sheet.changed")(told()));
    await rest();
    expect(document.querySelector('[role="alert"]')?.textContent).toContain("could not be done");

    refuse = {};
    await act(async () => heard("sheet.changed")(told()));
    await rest();
    expect(words()).toEqual(["Milk", "Bread"]);
    expect(document.querySelector('[role="alert"]')).toBeNull();
  });

  it("draws a note's icons once it is reached, by the pointer or by the keyboard", async () => {
    await started();
    const drawn = (said: string) => note(said).querySelectorAll(".tools .glyph").length;
    const names = [...note("Milk").querySelectorAll(".tools button")].map((one) =>
      one.getAttribute("aria-label"),
    );
    expect(names).toHaveLength(3);
    expect(names.every(Boolean)).toBe(true);
    expect([drawn("Milk"), drawn("Bread")]).toEqual([0, 0]);
    await act(async () => note("Milk").querySelector<HTMLElement>(".tools button")?.focus());
    expect([drawn("Milk"), drawn("Bread")]).toEqual([2, 0]);
    await act(async () => {
      note("Bread").dispatchEvent(new MouseEvent("pointerover", { bubbles: true }));
    });
    expect([drawn("Milk"), drawn("Bread")]).toEqual([2, 2]);
  });
  it("removes one", async () => {
    await started();
    await press(button("Remove this idea", note("Milk")));
    await rest(PAUSE_MS);
    expect(kept).not.toContain("Milk");
  });

  it("moves one with the keyboard, and not past the end", async () => {
    await started();
    const down = (said: string, key: string) =>
      act(async () => {
        note(said).dispatchEvent(
          new KeyboardEvent("keydown", { key, altKey: true, bubbles: true }),
        );
      });
    await down("Milk", "ArrowUp");
    expect(words()).toEqual(["Milk", "Bread"]);
    await down("Milk", "ArrowDown");
    expect(words()).toEqual(["Bread", "Milk"]);
    await rest(PAUSE_MS);
    expect(kept.indexOf("Milk")).toBeLessThan(kept.indexOf("Bread"));
  });

  it("slides the ones that change place, unless the person asked for less motion", async () => {
    const animate = vi.fn();
    Object.defineProperty(HTMLElement.prototype, "animate", { value: animate, configurable: true });
    vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (
      this: HTMLElement,
    ) {
      return {
        left: Number(this.dataset.shown ?? 0) * 200,
        top: 0,
        width: 100,
        height: 100,
      } as DOMRect;
    });
    const less = vi.fn(() => ({ matches: false }));
    vi.stubGlobal("matchMedia", less);
    await started();
    const swap = () =>
      act(async () => {
        document
          .querySelector(".sticky")
          ?.dispatchEvent(
            new KeyboardEvent("keydown", { key: "ArrowDown", altKey: true, bubbles: true }),
          );
      });
    await swap();
    expect(animate).toHaveBeenCalledTimes(2);

    less.mockReturnValue({ matches: true });
    await swap();
    expect(animate).toHaveBeenCalledTimes(2);
    vi.restoreAllMocks();
    Reflect.deleteProperty(HTMLElement.prototype, "animate");
  });

  it("moves one that is dragged onto another, and not one barely touched", async () => {
    await started();
    const box = (left: number) => ({ left, top: 0, width: 100, height: 100 }) as DOMRect;
    vi.spyOn(note("Milk"), "getBoundingClientRect").mockReturnValue(box(0));
    vi.spyOn(note("Bread"), "getBoundingClientRect").mockReturnValue(box(200));
    const point = (kind: string, clientX: number, on: EventTarget = window) =>
      act(async () => {
        on.dispatchEvent(
          new MouseEvent(kind, {
            bubbles: true,
            cancelable: true,
            clientX,
            clientY: 50,
            buttons: 1,
          }),
        );
      });
    await point("pointerdown", 50, note("Milk"));
    await point("pointermove", 53);
    await point("pointerup", 53);
    expect(words()).toEqual(["Milk", "Bread"]);

    await point("pointerdown", 50, note("Milk"));
    await point("pointermove", 240);
    expect(note("Bread").dataset.target).toBe("");
    await point("pointerup", 240);
    expect(words()).toEqual(["Bread", "Milk"]);
  });

  it("only shows them when it may not write, or when there is more than it was given", async () => {
    await started(told({ writable: false }));
    expect(document.querySelector("textarea")).toBeNull();
    expect(button("New idea")).toBeUndefined();

    cut = true;
    await act(async () => heard("sheet.changed")(told()));
    await rest();
    expect(document.querySelector("textarea")).toBeNull();
  });

  it("shows what someone else wrote when Tisty says the sheet changed", async () => {
    await started();
    kept = `${HEAD}${BREAD}`;
    await act(async () => heard("sheet.changed")(told()));
    await rest();
    expect(words()).toEqual(["Bread"]);
  });

  it("says why it could not keep a change, and leaves it on the wall", async () => {
    await started();
    refuse["docs.update"] = "locked";
    await type(note("Bread").querySelector("textarea") as HTMLTextAreaElement, "Rye bread");
    await rest(PAUSE_MS);
    expect(document.querySelector('[role="alert"]')?.textContent).toContain("is locked");
    expect(words()).toContain("Rye bread");
  });
});

describe("where an idea may go", () => {
  it("becomes a task, says so for eight seconds and opens it", async () => {
    await started();
    await press(button("Turn into a task", note("Milk")));
    expect(asked("docs.moveEntry")[0]?.args).toMatchObject({
      heading: "2026-12-21 09:30 · coral",
      text: "Milk",
      kind: "task",
    });
    expect(words()).toEqual(["Bread"]);
    expect(document.querySelector('[role="status"]')?.textContent).toContain(
      "Now a task: «Buy milk»",
    );
    await press(button("See the task"));
    expect(bridge.open).toHaveBeenCalledWith({ kind: "task", id: "made" });

    await rest(SENT_FOR_MS);
    expect(document.querySelector('[role="status"]')).toBeNull();
  });

  it("goes to today's diary", async () => {
    await started();
    await press(button("File in a document", note("Milk")));
    await press(document.querySelector(".found button") as HTMLElement);
    expect(asked("docs.moveEntry")[0]?.args).toMatchObject({ kind: "diary" });
    expect(document.querySelector('[role="status"]')?.textContent).toContain(
      "end of «Today's diary»",
    );
    await press(button("Open it"));
    expect(bridge.open).toHaveBeenCalledWith({ kind: "doc", id: "made" });
  });

  it("goes to a document, the last written first and never one that takes nothing", async () => {
    docs = [
      doc("sheet"),
      doc("Old", { changedAt: "2026-01-01" }),
      doc("New", { changedAt: "2026-12-01", pageOf: "Old" }),
      doc("Locked", { locked: true }),
      doc("Away", { archived: true }),
    ];
    await started();
    await press(button("File in a document", note("Milk")));
    const found = () => [...document.querySelectorAll(".found li")].map((one) => one.textContent);
    expect(found()).toEqual(["Today's diary Diary", "New Old", "Old "]);

    const query = document.querySelector("dialog input") as HTMLInputElement;
    await type(query, "zzz");
    expect(found()).toEqual(["No document by that name"]);
    await type(query, "new");
    await act(async () => {
      query.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
    });
    await rest();
    expect(asked("docs.moveEntry")[0]?.args).toMatchObject({ kind: "doc", to: "New" });
    expect(document.querySelector('[role="status"]')?.textContent).toContain("end of «New»");
    await press(button("Open it"));
    expect(bridge.open).toHaveBeenCalledWith({ kind: "doc", id: "made" });
  });

  const found = (name: string) =>
    [...document.querySelectorAll<HTMLElement>(".found button")].find((one) =>
      one.textContent?.startsWith(name),
    ) as HTMLElement;
  it.each([
    ["task", "Now a task: «Buy milk»", "See the task", { kind: "task", id: "made" }],
    ["diary", "Filed at the end of «Today's diary»", "Open it", { kind: "doc", id: "made" }],
    ["doc", "Filed at the end of «New»", "Open it", { kind: "doc", id: "made" }],
  ])(
    "says where it went and that it is here too when it could not leave: %s",
    async (kind, told, opens, at) => {
      docs = [doc("sheet"), doc("New")];
      await started();
      stays = true;
      if (kind === "task") await press(button("Turn into a task", note("Milk")));
      else {
        await press(button("File in a document", note("Milk")));
        await press(found(kind === "doc" ? "New" : "Today's diary"));
      }

      expect(asked("docs.moveEntry").map(({ args }) => args.kind)).toEqual([kind]);
      expect(words()).toEqual(["Milk", "Bread"]);
      expect(document.querySelector('[role="status"]')?.textContent).toContain(told);
      expect(document.querySelector('[role="alert"]')?.textContent).toContain(
        "still on this sheet",
      );
      await press(button(opens));
      expect(bridge.open).toHaveBeenCalledWith(at);
    },
  );

  it("stays where it was when it could not go, and says why", async () => {
    await started();
    refuse["docs.moveEntry"] = "busy";
    await press(button("Turn into a task", note("Milk")));
    expect(words()).toEqual(["Milk", "Bread"]);
    expect(document.querySelector('[role="alert"]')?.textContent).toContain("Something else");
    expect(document.querySelector('[role="status"]')).toBeNull();
  });
});

describe("ideas an assistant marked", () => {
  const marked = (heading: string, text: string) => ({
    heading,
    text,
    mark: { at: "2026-12-20T10:00:00Z", said: "Already bought", via: "Robin", reason: "obsolete" },
  });
  beforeEach(() => {
    marks = [marked("2026-12-21 09:30 · coral", "Milk")];
  });

  it("say who marked them and why, and lose the mark on request", async () => {
    await started();
    expect(document.querySelector(".bar")?.textContent).toContain("Robin says one idea");
    expect(note("Milk").textContent).toContain("Out of date");
    expect(note("Milk").textContent).toContain("Already bought");
    expect(note("Milk").querySelector(".corner")?.getAttribute("title")).toContain("Robin");
    await press(button("Remove the mark", note("Milk")));
    expect(asked("docs.unflag")[0]?.args).toMatchObject({ doc: "sheet", text: "Milk" });
    expect(document.querySelector(".bar")).toBeNull();
  });

  it("open the document they name", async () => {
    docs = [doc("sheet"), doc("Shopping")];
    const pointing = {
      ...marked("2026-12-21 09:30 · coral", "Milk").mark,
      instead: { kind: "doc", id: "Shopping", heading: null },
    };
    marks = [
      {
        heading: "2026-12-21 09:30 · coral",
        text: "Milk",
        mark: { ...pointing, reason: "duplicate" },
      },
    ];
    await started();
    expect(note("Milk").textContent).toContain("A copy of «Shopping»");
    await press(button("Shopping", note("Milk")));
    expect(bridge.open).toHaveBeenCalledWith({ kind: "doc", id: "Shopping" });
  });

  describe("as gone to a task", () => {
    const TASK = "01MA57TQTN3JM9HTCWR4A3HF8N";
    beforeEach(() => {
      const [one] = marks as ReturnType<typeof marked>[];
      const instead = { kind: "task", id: TASK, heading: null };
      marks = [{ ...one, mark: { ...one.mark, reason: "moved", instead } }];
    });

    it("name it and open it, and read no other task", async () => {
      await started();
      expect(note("Milk").textContent).toContain("Moved to «Buy milk»");
      await press(button("Buy milk", note("Milk")));
      expect(bridge.open).toHaveBeenCalledWith({ kind: "task", id: TASK });
      expect(calls.filter(({ method }) => method.startsWith("tasks."))).toEqual([
        { method: "tasks.get", args: { id: TASK } },
      ]);
    });

    it("say it is a task, and all else goes on, when the person does not let it read them", async () => {
      permissions = [];
      await started();
      expect(note("Milk").textContent).toContain("Moved to a task");
      expect(document.querySelector('[role="alert"]')).toBeNull();
      await press(button("Remove the mark", note("Milk")));
      expect(document.querySelector(".bar")).toBeNull();
      expect(words()).toEqual(["Milk", "Bread"]);
      expect(asked("tasks.get")).toHaveLength(0);
    });

    it("name every one of many, asking for one at a time", async () => {
      const all = Array.from({ length: 40 }, (_, at) => ({
        ...marked("2026-12-20 09:30", `Idea ${at}`),
        mark: {
          reason: "moved",
          instead: { kind: "task", id: TASK.slice(0, -2) + String(at + 10), heading: null },
          at: "",
          said: "",
        },
      }));
      marks = all;
      kept = `${HEAD}${all.map((one) => idea(one.heading, one.text)).join("\n")}`;
      await started();
      expect([...document.querySelectorAll(".why")].map((one) => one.textContent)).toEqual(
        all.map(() => "◆ Moved to «Buy milk»"),
      );
      expect(mostAsking).toBe(1);
    });

    it("say so when that task is gone", async () => {
      refuse["tasks.get"] = "missing";
      await started();
      expect(note("Milk").textContent).toContain("Moved to «something that no longer exists»");
    });

    it("read no task when none is pointed at", async () => {
      marks = [marked("2026-12-21 09:30 · coral", "Milk")];
      await started();
      expect(asked("tasks.get")).toHaveLength(0);
    });
  });

  it("say no document is gone while the list of them could not be read", async () => {
    const [one] = marks as ReturnType<typeof marked>[];
    const instead = { kind: "doc", id: "Shopping", heading: null };
    marks = [{ ...one, mark: { ...one.mark, reason: "moved", instead } }];
    refuse["docs.list"] = "busy";
    await started();
    expect(note("Milk").textContent).toContain("Moved to «…»");
  });

  it("lose the rest when one was already gone", async () => {
    marks = [...marks, marked("2026-12-20 09:30 · teal", "Bread")];
    await started();
    refuse["docs.unflag"] = "missing";
    await press(button("Unmark all 2"));
    expect(asked("docs.unflag")).toHaveLength(2);
    expect(document.querySelector('[role="alert"]')).toBeNull();
  });

  it("go one by one without a question, and all at once after one", async () => {
    marks = [...marks, marked("2026-12-20 09:30 · teal", "Bread")];
    await started();
    await press(button("Delete all 2"));
    expect(document.querySelector("dialog")?.textContent).toContain("«Milk»");
    await press(button("Cancel"));
    expect(document.querySelector("dialog")).toBeNull();
    expect(words()).toHaveLength(2);

    await press(button("Delete all 2"));
    await press(button("Delete all 2", document.querySelector("dialog") as HTMLElement));
    await rest(PAUSE_MS);
    expect(kept).not.toContain("[!IDEA]");
  });
});
