import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Filed } from "../core";
import { t } from "../locales";
import { writing } from "../plugins/writing";
import { PATIENCE, queued } from "../saving";
import Docs from "../ui/Docs";

const store = vi.hoisted(() => ({ bodies: {} as Record<string, string>, read: [] as string[] }));

vi.mock("../desk", async (real) => ({
  ...(await real<typeof import("../desk")>()),
  useDesk: () => ({ papersChanged: () => {} }),
  useDeskActs: () => ({ papersChanged: () => {} }),
}));
vi.mock("@tauri-apps/api/core", async () => ({
  invoke: (await import("./opened")).opening((cmd: string, args?: Record<string, unknown>) => {
    if (cmd !== "doc_read") return Promise.resolve(null);
    store.read.push(String(args?.id));
    return Promise.resolve(store.bodies[String(args?.id)] ?? "");
  }),
}));
vi.mock("../ui/Sheet", () => ({
  default: ({ value }: { value: string }) => <output aria-label="editor">{value}</output>,
}));

const filed = (file: string, folder: string | null = null): Filed => ({
  id: `id-${file}`,
  file,
  title: file,
  folder,
  archived: false,
  away: false,
});
const known = [filed("one"), filed("two", "shelf")];
const pass = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));
const said = () => screen.queryByRole("status")?.textContent ?? "";
const shown = () => screen.queryByLabelText("editor")?.textContent;

let ends = () => {};
const late = () => new Promise<void>((done) => (ends = done));

beforeEach(() => {
  vi.useFakeTimers();
  store.bodies = { one: "first", two: "half" };
  store.read = [];
});
afterEach(async () => {
  ends();
  await pass(PATIENCE);
  cleanup();
  vi.useRealTimers();
});

const drawn = (open: string) => {
  const onDoc = vi.fn();
  const onFolder = vi.fn();
  const all = { known, onKept: () => {}, onError: () => {}, onDoc, onFolder };
  const view = render(<Docs open={open} {...all} />);
  return { onDoc, onFolder, turn: (to: string) => view.rerender(<Docs open={to} {...all} />) };
};

describe("opening a document whose last words are still being written", () => {
  it("says so after a second, and shows it whole once they are", async () => {
    void queued("two", late);
    drawn("two");
    await pass(900);
    expect(said()).not.toContain(t("lastWordsSaving"));
    await pass(200);
    expect(said()).toContain(t("lastWordsSaving"));
    expect(screen.queryByRole("button", { name: t("lastWordsBack") })).toBeNull();

    await pass(15_000);
    expect(store.read).toEqual([]);
    store.bodies.two = "whole";
    ends();
    await pass(100);

    expect(shown()).toBe("whole");
    expect(said()).not.toContain(t("lastWordsSaving"));
  });

  it("waits for what a plugin writes in it from another document's page", async () => {
    writing("scribe", "docs.append", { id: "two" }, late());
    drawn("two");
    await pass(2_000);
    expect(said()).toContain(t("lastWordsSaving"));
    expect(store.read).toEqual([]);

    ends();
    await pass(100);
    expect(shown()).toBe("half");
  });

  it("asks at thirty seconds, and goes on waiting if told so, never showing it half written", async () => {
    void queued("two", late);
    drawn("two");
    await pass(PATIENCE + 100);
    expect(said()).toContain(t("lastWordsSlow"));

    fireEvent.click(screen.getByRole("button", { name: t("lastWordsWait") }));
    expect(said()).toContain(t("lastWordsSaving"));
    await pass(PATIENCE + 100);
    expect(said()).toContain(t("lastWordsSlow"));
    expect(store.read).toEqual([]);
  });

  it("goes back to the document it came from, and stays there when the words land", async () => {
    const { onDoc, turn } = drawn("one");
    await pass(100);
    expect(shown()).toBe("first");
    void queued("two", late);
    turn("two");
    await pass(PATIENCE + 100);
    expect(shown()).toBeUndefined();

    fireEvent.click(screen.getByRole("button", { name: t("lastWordsBack") }));
    expect(onDoc).toHaveBeenCalledWith("one");
    turn("one");
    await pass(100);
    expect(shown()).toBe("first");
    ends();
    await pass(100);
    expect(shown()).toBe("first");
  });

  it("waits as well for the last words of the one it goes back to", async () => {
    const { turn } = drawn("one");
    await pass(100);
    void queued("two", late);
    turn("two");
    await pass(PATIENCE + 100);
    const second = ends;
    void queued("one", late);
    store.bodies.one = "first, whole";
    fireEvent.click(screen.getByRole("button", { name: t("lastWordsBack") }));
    turn("one");
    await pass(500);
    expect(shown()).toBeUndefined();

    ends();
    await pass(100);
    expect(shown()).toBe("first, whole");
    second();
  });

  it("goes back to its folder when no document was open", async () => {
    void queued("two", late);
    const { onFolder } = drawn("two");
    await pass(PATIENCE + 100);
    fireEvent.click(screen.getByRole("button", { name: t("lastWordsBack") }));
    expect(onFolder).toHaveBeenCalledWith("shelf");
  });
});
