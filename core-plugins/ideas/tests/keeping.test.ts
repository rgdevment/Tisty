import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const bridge = vi.hoisted(() => ({ call: vi.fn() }));
vi.mock("../src/bridge", () => ({ ...bridge, Refused: class Refused extends Error {} }));

import { Refused } from "../src/bridge";
import { keeper, PAUSE_MS, type Sheet } from "../src/keeping";

let kept: string;
let calls: { method: string; args: Record<string, unknown> }[];
let refuse: Record<string, string | undefined>;
let shown: Sheet[];
let failed: unknown[];

const print = () => `print of ${kept}`;
const asked = (method: string) => calls.filter((one) => one.method === method);
const made = () =>
  keeper(
    "sheet",
    (sheet) => shown.push(sheet),
    (why) => failed.push(why),
  );
const say = (more: string) => (body: string) => `${body}${more}`;

beforeEach(() => {
  vi.useFakeTimers();
  kept = "a";
  calls = [];
  refuse = {};
  shown = [];
  failed = [];
  bridge.call.mockImplementation(async (method: string, args: Record<string, unknown>) => {
    calls.push({ method, args });
    const why = refuse[method];
    if (why) throw new Refused(why);
    if (method === "docs.read") return { id: "sheet", print: print(), body: { text: kept } };
    if (method === "docs.update") {
      if (args.print !== print()) throw new Refused("changed");
      kept = args.text as string;
      return { id: "sheet", print: print() };
    }
    return method === "docs.moveEntry" ? { id: "made" } : null;
  });
});

afterEach(() => vi.useRealTimers());

describe("what is changed on the sheet", () => {
  it("is held at once and written once, after a pause in the typing", async () => {
    const keep = made();
    await keep.look();
    keep.change(say("b"));
    await vi.advanceTimersByTimeAsync(PAUSE_MS - 1);
    keep.change(say("c"));
    expect(shown.at(-1)?.body).toBe("abc");
    expect(asked("sheet.hold").map(({ args }) => args.text)).toEqual(["ab", "abc"]);
    expect(asked("docs.update")).toHaveLength(0);

    await vi.advanceTimersByTimeAsync(PAUSE_MS);
    expect(asked("docs.update")).toHaveLength(1);
    expect(kept).toBe("abc");
    expect(failed).toEqual([]);
  });

  it("is made again on the newest words when someone else wrote first", async () => {
    const keep = made();
    await keep.look();
    kept = "z";
    keep.change(say("b"));
    await keep.flush();
    expect(kept).toBe("zb");
    expect(shown.at(-1)?.body).toBe("zb");
  });

  it("is not made twice when it landed and nobody said so", async () => {
    const keep = made();
    await keep.look();
    keep.change(say("b"));
    kept = "ab";
    await keep.look();
    expect(shown.at(-1)?.body).toBe("ab");
    expect(asked("sheet.hold").at(-1)?.args.text).toBeNull();

    refuse["docs.update"] = "timeout";
    keep.change(say("c"));
    await keep.flush();
    refuse = {};
    kept = "abc";
    keep.change(say("d"));
    await keep.look();
    await keep.flush();
    expect(kept).toBe("abcd");
  });

  it("writes nothing when it ends as it was, and holds nothing", async () => {
    const keep = made();
    await keep.look();
    keep.change(say("b"));
    keep.change((body) => body.slice(0, -1));
    await keep.flush();
    expect(asked("docs.update")).toHaveLength(0);
    expect(asked("sheet.hold").at(-1)?.args.text).toBeNull();
  });

  it("stays on the screen and is said when it could not be written, and goes in the next try", async () => {
    const keep = made();
    await keep.look();
    refuse["docs.update"] = "locked";
    keep.change(say("b"));
    await keep.flush();
    expect(failed.map((why) => (why as Error).message)).toEqual(["locked"]);
    expect(shown.at(-1)?.body).toBe("ab");

    refuse = {};
    await keep.flush();
    expect(kept).toBe("ab");
  });
});

describe("an idea that goes somewhere else", () => {
  it("goes by its heading once what was typed is written, and the sheet is read again", async () => {
    const keep = made();
    await keep.look();
    keep.change(say("b"));
    expect(await keep.move("today", "Bread", { kind: "entry", to: "diary" })).toEqual({
      id: "made",
    });
    expect(asked("docs.moveEntry")[0]?.args).toEqual({
      id: "sheet",
      entry: "today",
      text: "Bread",
      print: "print of ab",
      kind: "entry",
      to: "diary",
    });
    expect(calls.at(-1)?.method).toBe("docs.read");
  });

  it("does not go while what was typed could not be written", async () => {
    const keep = made();
    await keep.look();
    refuse["docs.update"] = "busy";
    keep.change(say("b"));
    await expect(keep.move("today", "Bread", { kind: "task" })).rejects.toThrow("changed");
    expect(asked("docs.moveEntry")).toHaveLength(0);
  });
});
