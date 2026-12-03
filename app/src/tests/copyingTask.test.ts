import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const board = vi.hoisted(() => ({
  html: null as string | null,
  plain: null as string | null,
  refuses: false,
}));

vi.mock("../core", () => ({
  copiedHtml: (html: string, plain: string) => {
    if (board.refuses) return Promise.reject(new Error("no clipboard here"));
    board.html = html;
    board.plain = plain;
    return Promise.resolve();
  },
  copied: () => Promise.resolve(),
  docRead: () => Promise.resolve(""),
  docPlain: () => Promise.resolve(""),
  docAddress: () => Promise.resolve(""),
  noteTrouble: () => Promise.resolve(),
}));

import { asTaskLink } from "../copying";
import { arrival, TISTY_MARKDOWN } from "../ui/clipboarding";

class FakeData {
  store = new Map<string, string>();
  setData(type: string, value: string) {
    this.store.set(type, value);
  }
  getData(type: string) {
    return this.store.get(type) ?? "";
  }
}

const raising = (data: FakeData | null) => {
  const spy = vi.fn(() => {
    for (const name of ["beforecopy", "copy"]) {
      const event = new Event(name, { cancelable: true }) as ClipboardEvent;
      Object.defineProperty(event, "clipboardData", { value: data });
      window.dispatchEvent(event);
    }
    return true;
  });
  Object.defineProperty(document, "execCommand", { value: spy, configurable: true });
  return spy;
};

const refusing = () =>
  Object.defineProperty(document, "execCommand", { value: () => false, configurable: true });

beforeEach(() => {
  board.html = null;
  board.plain = null;
  board.refuses = false;
});

afterEach(() => {
  Reflect.deleteProperty(document, "execCommand");
});

describe("copying the link of a task", () => {
  it("writes the tisty words, the address and an anchor through a copy event", async () => {
    const data = new FakeData();
    raising(data);

    await asTaskLink("01ABC", "Llamar al banco");

    expect(data.store.get(TISTY_MARKDOWN)).toBe("[Llamar al banco](tisty:task/01ABC)");
    expect(data.store.get("text/plain")).toBe("tisty://task?id=01ABC");
    expect(data.store.get("text/html")).toBe('<a href="tisty://task?id=01ABC">Llamar al banco</a>');
    expect(board.html).toBeNull();
  });

  it("lands in Tisty as the named link and elsewhere as the address", async () => {
    const data = new FakeData();
    raising(data);

    await asTaskLink("01ABC", "Revisión [v2]");

    expect(arrival(data as unknown as DataTransfer)).toEqual({
      kind: "own",
      text: String.raw`[Revisión \[v2\]](tisty:task/01ABC)`,
    });
  });

  it("escapes a title with markup in the html face", async () => {
    const data = new FakeData();
    raising(data);

    await asTaskLink("01ABC", "Pagar <b>luz</b> & agua");

    expect(data.store.get("text/html")).toBe(
      '<a href="tisty://task?id=01ABC">Pagar &lt;b&gt;luz&lt;/b&gt; &amp; agua</a>',
    );
  });

  it("falls back to html and the address when no copy event arrives", async () => {
    refusing();

    await asTaskLink("01ABC", "Llamar al banco");

    expect(board.html).toBe('<a href="tisty://task?id=01ABC">Llamar al banco</a>');
    expect(board.plain).toBe("tisty://task?id=01ABC");
  });

  it("says the clipboard failed when the fallback refuses", async () => {
    refusing();
    board.refuses = true;

    await expect(asTaskLink("01ABC", "Llamar")).rejects.toEqual({ code: "noClipboard" });
  });
});
