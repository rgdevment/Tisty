import { beforeEach, describe, expect, it, vi } from "vitest";

const ipc = vi.hoisted(() => ({ call: vi.fn() }));
vi.mock("../api/plugins", () => ({
  callToken: () => "token",
  pluginCall: ipc.call,
  pluginCancel: vi.fn().mockResolvedValue(undefined),
}));

import { draftLeft, draftOf, letDraftGo } from "../drafts";
import { asideWords, letAsideGo } from "../keptAside";
import type { Method } from "../plugins/bridge";
import { holdOn } from "../plugins/sheetHold";
import { busy, leftUnsaved, settled } from "../saving";

const FILE = "ideas.md";
const DOC = "doc-1";

const disk = { text: "", print: "", writes: [] as string[], refuse: "" };
const says = (text: string) => {
  disk.text = text;
  disk.print = `print of ${text}`;
};
const rust = async (_id: string, name: string, args: unknown) => {
  const asked = args as { id: string; print?: string; text?: string };
  if (name === "docs.get")
    return { id: DOC, print: disk.print, body: { text: disk.text, cut: false } };
  if (disk.refuse) throw disk.refuse;
  if (asked.print !== disk.print) throw "changed";
  disk.writes.push(asked.text ?? "");
  says(asked.text ?? "");
  return { id: DOC, print: disk.print };
};

const opened = (writable = true) => {
  const relay = (name: string): Method => ({
    permission: name,
    run: (args) => ipc.call("ideas", name, args),
  });
  const methods: Record<string, Method> = {
    "docs.get": relay("docs.get"),
    "docs.update": relay("docs.update"),
  };
  const shown = { plugin: "ideas", doc: DOC, file: FILE, writable: () => writable };
  const pending = holdOn(shown, methods);
  return {
    pending,
    say: (text: unknown) => pending.say({ text }),
    read: () => methods["docs.get"].run({ id: DOC }) as Promise<{ print: string }>,
    write: (print: string, text: string) =>
      methods["docs.update"].run({ id: DOC, print, text }) as Promise<{ print: string }>,
  };
};

beforeEach(() => {
  says("one");
  disk.writes = [];
  disk.refuse = "";
  letAsideGo(FILE);
  letDraftGo(FILE);
  ipc.call.mockReset().mockImplementation(rust);
});

describe("a crash before a sheet writes", () => {
  it("leaves its last key as a draft over what the document said, until the words land", async () => {
    const page = opened();
    await page.read();
    await page.say("one and t");
    await page.say("one and two");
    expect(draftOf(FILE)).toMatchObject({ words: "one and two", base: "one" });

    await page.write(disk.print, "one and two");
    expect(draftOf(FILE)).toBeUndefined();

    await page.say("one, two and three");
    expect(draftOf(FILE)).toMatchObject({ words: "one, two and three", base: "one and two" });
    page.pending.close(Promise.resolve());
    await settled();
    expect(disk.text).toBe("one, two and three");
    expect(draftOf(FILE)).toBeUndefined();
  });

  it("is told apart from a page still writing, whose draft nobody else takes", async () => {
    const page = opened();
    await page.read();
    await page.say("one and two");
    expect(draftLeft(FILE)).toBeUndefined();

    disk.refuse = "busy";
    page.pending.close(Promise.resolve());
    await settled();
    expect(asideWords(FILE)).toBe("one and two");
    expect(draftLeft(FILE)).toBeUndefined();
  });
});

describe("what a sheet has not written yet", () => {
  it("is written by Tisty when the page goes before writing it", async () => {
    const page = opened();
    await page.read();
    await page.say("one and two");

    page.pending.close(Promise.resolve());
    expect(busy(FILE)).toBeDefined();
    await settled();

    expect(disk.text).toBe("one and two");
    expect(asideWords(FILE)).toBeUndefined();
  });

  it("is not written again when the page's own write landed", async () => {
    const page = opened();
    const { print } = await page.read();
    await page.say("one and two");
    await page.write(print, "one and two");

    page.pending.close(Promise.resolve());
    await settled();

    expect(disk.writes).toEqual(["one and two"]);
  });

  it("waits for a write on its way and goes on top of it", async () => {
    const page = opened();
    const { print } = await page.read();
    await page.say("one and");
    const first = page.write(print, "one and");
    await page.say("one and two");

    page.pending.close(Promise.resolve());
    await first;
    await settled();

    expect(disk.writes).toEqual(["one and", "one and two"]);
    expect(asideWords(FILE)).toBeUndefined();
  });

  it("goes back to what was there even with the write in between still on its way", async () => {
    const page = opened();
    const { print } = await page.read();
    const { print: next } = await page.write(print, "two");
    const first = page.write(next, "three");
    await page.say("two");

    page.pending.close(Promise.resolve());
    await first;
    await settled();

    expect(disk.text).toBe("two");
  });

  it("is written when it goes back to its own words after somebody else changed them", async () => {
    const page = opened();
    const { print } = await page.read();
    await page.write(print, "two");
    says("two and three");
    await page.read();
    await page.say("two");

    page.pending.close(Promise.resolve());
    await settled();

    expect(disk.text).toBe("two");
  });

  it("is set aside for the person when somebody else wrote meanwhile, or Rust refuses it", async () => {
    const page = opened();
    await page.read();
    await page.say("one and two");
    says("another one");

    page.pending.close(Promise.resolve());
    await settled();

    expect(disk.text).toBe("another one");
    expect(asideWords(FILE)).toBe("one and two");

    letAsideGo(FILE);
    disk.refuse = "denied";
    const next = opened();
    await next.read();
    await next.say("mine");
    next.pending.close(Promise.resolve());
    await settled();
    expect(asideWords(FILE)).toBe("mine");
  });

  it("is written before Tisty closes, and the page goes on over it without writing twice", async () => {
    const page = opened();
    const { print } = await page.read();
    await page.say("one and two");

    expect(await leftUnsaved()).toBe(false);
    expect(disk.text).toBe("one and two");

    await page.write(print, "one and two");
    await page.write(print, "one, two and three");
    expect(disk.writes).toEqual(["one and two", "one, two and three"]);
  });

  it("holds Tisty's closing while it cannot be written, with the page still there", async () => {
    const page = opened();
    await page.read();
    await page.say("one and two");
    disk.refuse = "busy";

    expect(await leftUnsaved()).toBe(true);
    expect(asideWords(FILE)).toBeUndefined();

    disk.refuse = "";
    expect(await leftUnsaved()).toBe(false);
    expect(disk.text).toBe("one and two");
  });

  it("is locked where nobody may write now, and refused when it is no text or too much of it", async () => {
    await expect(opened(false).say("x")).rejects.toMatchObject({ code: "locked" });
    await expect(opened().say(7)).rejects.toMatchObject({ code: "invalid" });
    await expect(opened().say("a".repeat(500_001))).rejects.toMatchObject({ code: "too-big" });
  });
});
