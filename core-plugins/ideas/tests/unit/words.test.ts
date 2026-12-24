import assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { MarkedIdea } from "tisty-api";
import { latestOf, type Named, stamped, type Tasks } from "../../src/core/marks.ts";
import { countSaid, markedBy, type Why, whyOf } from "../../src/ui/saying.ts";
import { filled, whyNot, wordsIn } from "../../src/words/index.ts";

const words = wordsIn("en");
const mark = (over: Partial<MarkedIdea["mark"]> = {}): MarkedIdea => ({
  heading: "h",
  text: "t",
  mark: {
    at: "2026-12-20T10:00:00Z",
    said: "",
    via: null,
    reason: null,
    instead: null,
    ...over,
  },
});

describe("the words", () => {
  it("are the same ones in every language, and a reason fits the quick capture", () => {
    for (const language of ["es-CL", "fr"]) {
      const said = wordsIn(language);
      assert.notEqual(said, words);
      assert.deepEqual(Object.keys(said).sort(), Object.keys(words).sort());
      assert.deepEqual(Object.keys(said.reasons).sort(), Object.keys(words.reasons).sort());
    }
    for (const said of [words, wordsIn("es"), wordsIn("fr")])
      for (const one of Object.values(said.reasons)) assert.ok((one?.length ?? 0) < 200);
    assert.equal(wordsIn("pt"), words);
  });

  it("say why it was refused, or the plain reason of what was being done", () => {
    assert.equal(whyNot(words, new Error("locked")), words.reasons.locked);
    assert.equal(whyNot(words, new Error("odd")), words.lost);
    assert.equal(whyNot(words, "odd", words.unkept), words.unkept);
    assert.equal(filled("«{{n}}»", "$& $1"), "«$& $1»");
  });
});

describe("an idea an assistant marked", () => {
  it("names who marked it, when it said so", () => {
    assert.equal(
      markedBy(mark({ via: "Robin" }).mark, words),
      "Robin says this idea has had its day",
    );
    assert.equal(markedBy(mark().mark, words), words.marked);
    assert.equal(countSaid([mark({ via: "Robin" })], words), "Robin says one idea has had its day");
    assert.equal(countSaid([mark()], words), words.oneMarked);
    assert.equal(
      countSaid([mark({ via: "Robin" }), mark({ via: "Robin" })], words),
      "Robin says 2 ideas have had their day",
    );
    assert.equal(
      countSaid([mark({ via: "Robin" }), mark()], words),
      "An agent says 2 ideas have had their day",
    );
  });

  it("dates the latest mark, with its day only when it was not today", () => {
    const marks = [mark(), mark({ at: "2026-12-21T10:00:00Z" })];
    assert.equal(latestOf(marks), "2026-12-21T10:00:00Z");
    assert.equal(latestOf([]), undefined);
    const at = new Date(2026, 11, 20, 10, 5);
    assert.equal(stamped(at.toISOString(), "en", at), "10:05 AM");
    assert.equal(stamped(at.toISOString(), "en", new Date(2026, 11, 22)), "Sun, Dec 20 10:05 AM");
  });

  it("says why, and names what it points to", () => {
    const notes = [{ heading: "there", text: "Bread" }];
    const docs = [{ id: "d1", title: "Trips" }] as never;
    const [task, away, kept, asked] = ["1", "2", "3", "4"].map((one) => one.repeat(26));
    const tasks: Tasks = new Map<string, Named>([
      [task, { title: "Buy milk" }],
      [away, "gone"],
      [kept, "unread"],
    ]);
    const said = ({ before, to, after }: Why) => `${before}${to?.name ?? ""}${after}`;
    const why = (over: Partial<MarkedIdea["mark"]>) =>
      said(whyOf(mark(over), { notes, docs, tasks }, words));
    assert.equal(why({ reason: "wrong" }), "Wrong");
    const doc = (id: string, heading: string | null = null) =>
      ({ kind: "doc", id, heading }) as const;
    const a = (id: string) => ({ kind: "task", id, heading: null }) as const;
    assert.equal(why({ reason: "duplicate", instead: doc("sheet", "there") }), "A copy of «Bread»");
    assert.equal(why({ reason: "moved", instead: doc("d1") }), "Moved to «Trips»");
    assert.equal(
      why({ reason: "superseded", instead: doc("d2") }),
      "Replaced by «something that no longer exists»",
    );
    assert.equal(why({ reason: "moved", instead: a(task) }), "Moved to «Buy milk»");
    assert.equal(
      why({ reason: "moved", instead: a(away) }),
      "Moved to «something that no longer exists»",
    );
    assert.equal(why({ reason: "moved", instead: a(kept) }), "Moved to a task");
    assert.equal(why({ reason: "duplicate", instead: a(kept) }), "A copy of a task");
    assert.equal(why({ reason: "superseded", instead: a(kept) }), "Replaced by a task");
    assert.equal(why({ reason: "moved", instead: a(asked) }), "Moved to «…»");
    const unread = { notes, docs: null, tasks: null };
    const early = (instead: MarkedIdea["mark"]["instead"]) =>
      said(whyOf(mark({ reason: "moved", instead }), unread, words));
    assert.equal(early(doc("d2")), "Moved to «…»");
    assert.equal(early(a(task)), "Moved to a task");
    assert.equal(why({ reason: null, via: "Robin" }), "Robin says this idea has had its day");
  });
});
