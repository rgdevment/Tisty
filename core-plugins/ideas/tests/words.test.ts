import type { MarkedIdea } from "tisty-api";
import { beforeEach, describe, expect, it, vi } from "vitest";

const bridge = vi.hoisted(() => ({ hello: vi.fn(), hear: vi.fn(), addEntry: vi.fn() }));
vi.mock("../src/bridge", () => ({ ...bridge, Unkept: class Unkept extends Error {} }));

import { countSaid, latestOf, markedBy, stamped, type Tasks, type Why, whyOf } from "../src/marks";
import { filled, whyNot, wordsIn } from "../src/words";

const words = wordsIn("en");
const mark = (over: Partial<MarkedIdea["mark"]> = {}): MarkedIdea => ({
  heading: "h",
  text: "t",
  mark: { at: "2026-12-20T10:00:00Z", said: "", ...over },
});

describe("the words", () => {
  it("are the same ones in every language, and a reason fits the quick capture", () => {
    for (const language of ["es-CL", "fr"]) {
      const said = wordsIn(language);
      expect(said).not.toBe(words);
      expect(Object.keys(said).sort()).toEqual(Object.keys(words).sort());
      expect(Object.keys(said.reasons).sort()).toEqual(Object.keys(words.reasons).sort());
    }
    for (const said of [words, wordsIn("es"), wordsIn("fr")])
      for (const one of Object.values(said.reasons)) expect(one?.length).toBeLessThan(200);
    expect(wordsIn("pt")).toBe(words);
  });

  it("say why it was refused, or the plain reason of what was being done", () => {
    expect(whyNot(words, new Error("locked"))).toBe(words.reasons.locked);
    expect(whyNot(words, new Error("odd"))).toBe(words.lost);
    expect(whyNot(words, "odd", words.unkept)).toBe(words.unkept);
    expect(filled("«{{n}}»", "$& $1")).toBe("«$& $1»");
  });
});

describe("an idea an assistant marked", () => {
  it("names who marked it, when it said so", () => {
    expect(markedBy(mark({ via: "Robin" }).mark, words)).toBe(
      "Robin says this idea has had its day",
    );
    expect(markedBy(mark().mark, words)).toBe(words.marked);
    expect(countSaid([mark({ via: "Robin" })], words)).toBe("Robin says one idea has had its day");
    expect(countSaid([mark()], words)).toBe(words.oneMarked);
    expect(countSaid([mark({ via: "Robin" }), mark({ via: "Robin" })], words)).toBe(
      "Robin says 2 ideas have had their day",
    );
    expect(countSaid([mark({ via: "Robin" }), mark()], words)).toBe(
      "An agent says 2 ideas have had their day",
    );
  });

  it("dates the latest mark, with its day only when it was not today", () => {
    const marks = [mark(), mark({ at: "2026-12-21T10:00:00Z" })];
    expect(latestOf(marks)).toBe("2026-12-21T10:00:00Z");
    expect(latestOf([])).toBeUndefined();
    const at = new Date(2026, 11, 20, 10, 5);
    expect(stamped(at.toISOString(), "en", at)).toBe("10:05 AM");
    expect(stamped(at.toISOString(), "en", new Date(2026, 11, 22))).toBe("Sun, Dec 20 10:05 AM");
  });

  it("says why, and names what it points to", () => {
    const notes = [{ heading: "there", text: "Bread" }];
    const docs = [{ id: "d1", title: "Trips" }] as never;
    const [task, away, kept, asked] = ["1", "2", "3", "4"].map((one) => one.repeat(26));
    const tasks: Tasks = new Map([
      [task, { title: "Buy milk" }],
      [away, "gone"],
      [kept, "unread"],
    ]);
    const said = ({ before, to, after }: Why) => `${before}${to?.name ?? ""}${after}`;
    const why = (over: Partial<MarkedIdea["mark"]>) =>
      said(whyOf(mark(over), { notes, docs, tasks }, words));
    expect(why({ reason: "wrong" })).toBe("Wrong");
    const doc = (id: string, heading: string | null = null) =>
      ({ kind: "doc", id, heading }) as const;
    const a = (id: string) => ({ kind: "task", id, heading: null }) as const;
    expect(why({ reason: "duplicate", instead: doc("sheet", "there") })).toBe("A copy of «Bread»");
    expect(why({ reason: "moved", instead: doc("d1") })).toBe("Moved to «Trips»");
    expect(why({ reason: "superseded", instead: doc("d2") })).toBe(
      "Replaced by «something that no longer exists»",
    );
    expect(why({ reason: "moved", instead: a(task) })).toBe("Moved to «Buy milk»");
    expect(why({ reason: "moved", instead: a(away) })).toBe(
      "Moved to «something that no longer exists»",
    );
    expect(why({ reason: "moved", instead: a(kept) })).toBe("Moved to a task");
    expect(why({ reason: "duplicate", instead: a(kept) })).toBe("A copy of a task");
    expect(why({ reason: "superseded", instead: a(kept) })).toBe("Replaced by a task");
    expect(why({ reason: "moved", instead: a(asked) })).toBe("Moved to «…»");
    const unread = { notes, docs: null, tasks: null };
    const early = (instead: MarkedIdea["mark"]["instead"]) =>
      said(whyOf(mark({ reason: "moved", instead }), unread, words));
    expect(early(doc("d2"))).toBe("Moved to «…»");
    expect(early(a(task))).toBe("Moved to a task");
    expect(why({ reason: null, via: "Robin" })).toBe("Robin says this idea has had its day");
  });
});

describe("Ideas in the quick capture", () => {
  beforeEach(async () => {
    vi.resetModules();
    for (const one of Object.values(bridge)) one.mockReset();
    bridge.hello.mockResolvedValue({ look: { language: "fr" } });
    await import("../src/index");
  });
  const taken = (text: string) => bridge.hear.mock.calls[0]?.[1]({ capture: "idea", text });

  it("adds one more idea, on a sheet named in the person's language", async () => {
    bridge.addEntry.mockResolvedValue({ id: "sheet" });
    expect(await taken("Du pain")).toBeNull();
    expect(bridge.addEntry).toHaveBeenCalledWith({
      kind: "ideas",
      text: "Du pain",
      title: "Idées",
    });
  });

  it("says why it was not kept", async () => {
    bridge.addEntry.mockRejectedValue(new Error("busy"));
    const { Unkept } = await import("../src/bridge");
    const why = await taken("Du pain").catch((one: unknown) => one);
    expect(why).toBeInstanceOf(Unkept);
    expect((why as Error).message).toBe(wordsIn("fr").reasons.busy);
  });
});
