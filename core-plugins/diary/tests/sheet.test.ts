import type { Hello, Look, SheetChangedArgs } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const bridge = vi.hoisted(() => ({
  hello: vi.fn(),
  hear: vi.fn(),
  addEntry: vi.fn(),
  resize: vi.fn(),
  open: vi.fn(),
}));
vi.mock("../src/bridge", () => bridge);

const look = (over: object = {}) =>
  ({
    theme: { ink: "#111" },
    urgent: "#c00",
    dark: false,
    language: "en",
    ...over,
  }) as unknown as Look;
const sheet = (doc: string | null): SheetChangedArgs => ({
  doc,
  title: "December",
  pageOfTitle: "Diary 2026",
  today: "2026-12-22",
  writable: true,
});
const heard = (method: string) =>
  bridge.hear.mock.calls.find(([one]) => one === method)?.[1] as (said: unknown) => unknown;
const write = (said: string) => {
  const text = document.querySelector("textarea") as HTMLTextAreaElement;
  text.value = said;
  text.dispatchEvent(new Event("input"));
  (document.querySelector(".send") as HTMLButtonElement).click();
};

let grown: () => void;
const started = async (doc: string | null = "today") => {
  bridge.hello.mockResolvedValue({
    tisty: 1,
    kind: "hello",
    look: look(),
    sheet: sheet(doc),
  } as Hello);
  await import("../src/sheet");
  await vi.waitFor(() => expect(document.querySelector(".send")).not.toBeNull());
};

beforeEach(() => {
  vi.resetModules();
  for (const one of Object.values(bridge)) one.mockReset();
  bridge.addEntry.mockResolvedValue({ id: "today" });
  bridge.resize.mockResolvedValue(undefined);
  bridge.open.mockResolvedValue(undefined);
  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(run: () => void) {
        grown = run;
      }
      observe() {}
    },
  );
});

afterEach(() => {
  vi.unstubAllGlobals();
  document.body.replaceChildren();
});

describe("the page above the days", () => {
  it("adds what is written to the diary and stays where it is when today is on the screen", async () => {
    await started();
    write("It rained");
    await vi.waitFor(() =>
      expect(bridge.addEntry).toHaveBeenCalledWith({ kind: "diary", text: "It rained" }),
    );
    await vi.waitFor(() => expect(document.querySelector("textarea")?.value).toBe(""));
    expect(bridge.open).not.toHaveBeenCalled();
  });

  it("adds one entry though Tisty is late to answer, however often it is sent meanwhile", async () => {
    let answers = (_: { id: string }) => {};
    bridge.addEntry.mockReturnValue(new Promise((done) => (answers = done)));
    await started();
    write("It rained");
    (document.querySelector(".send") as HTMLButtonElement).click();
    const text = document.querySelector("textarea") as HTMLTextAreaElement;
    text.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", ctrlKey: true }));
    answers({ id: "today" });

    await vi.waitFor(() => expect(text.value).toBe(""));
    (document.querySelector(".send") as HTMLButtonElement).click();
    expect(bridge.addEntry).toHaveBeenCalledTimes(1);
  });

  it("sticks a note as a note", async () => {
    await started();
    (document.querySelector(".stick") as HTMLButtonElement).click();
    write("Bread");
    await vi.waitFor(() =>
      expect(bridge.addEntry).toHaveBeenCalledWith({ kind: "diary", text: "Bread", note: true }),
    );
  });

  it("goes to today's page when it was written from another month, or from a closed day", async () => {
    await started("november");
    write("One");
    await vi.waitFor(() => expect(bridge.open).toHaveBeenCalledWith({ kind: "doc", id: "today" }));
    await vi.waitFor(() => expect(document.querySelector("textarea")?.value).toBe(""));

    heard("sheet.changed")(sheet("today"));
    write("Two");
    await vi.waitFor(() => expect(document.querySelector("textarea")?.value).toBe(""));
    expect(bridge.addEntry).toHaveBeenCalledTimes(2);
    expect(bridge.open).toHaveBeenCalledOnce();

    heard("sheet.changed")(sheet(null));
    write("Three");
    await vi.waitFor(() => expect(bridge.open).toHaveBeenCalledTimes(2));
  });

  it("tells Tisty how tall it is each time that changes", async () => {
    await started();
    vi.spyOn(HTMLDivElement.prototype, "getBoundingClientRect").mockReturnValue({
      height: 61.2,
    } as DOMRect);
    grown();
    expect(bridge.resize).toHaveBeenCalledWith({ height: 62 });
  });

  it("wears Tisty's colours and language, and changes with them without losing the words", async () => {
    await started();
    const root = document.documentElement;
    expect(root.style.getPropertyValue("--tisty-ink")).toBe("#111");
    expect(root.style.getPropertyValue("--tisty-urgent")).toBe("#c00");
    expect(root.dataset.theme).toBe("light");
    expect(root.style.colorScheme).toBe("light");

    const text = document.querySelector("textarea") as HTMLTextAreaElement;
    text.value = "half";
    heard("look.changed")(look({ dark: true, language: "fr" }));
    expect(root.dataset.theme).toBe("dark");
    expect(root.style.colorScheme).toBe("dark");
    expect(root.lang).toBe("fr");
    expect(text.placeholder).toBe("Que s'est-il passé aujourd'hui ?");
    expect(text.value).toBe("half");
  });
});
