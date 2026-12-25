import { act, cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import type { Filed } from "../core";
import Docs from "../ui/Docs";

const BODY = "# uno\n\n```math\nx^2\n```\n";
const DRAWN =
  '<h1 data-at="0-6"><span data-src="2-5">uno</span></h1>' +
  '<div class="math" data-at="7-26"><math><mi>x</mi></math></div>';

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
}));

vi.mock("../desk", async (real) => ({
  ...(await real<typeof import("../desk")>()),
  useDesk: () => ({ papersChanged: () => {} }),
  useDeskActs: () => ({ papersChanged: () => {} }),
}));
vi.mock("@tauri-apps/api/core", async () => ({
  invoke: (await import("./opened")).opening((cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "doc_read") return Promise.resolve(BODY);
    if (cmd === "piece_in_place") return Promise.resolve("x^2\n");
    if (cmd === "piece_put_back")
      return Promise.resolve(String(args?.text).replace("x^2", String(args?.now).trim()));
    if (cmd === "doc_drawn" || cmd === "doc_placed")
      return Promise.resolve(new TextEncoder().encode(DRAWN).buffer);
    return Promise.resolve(null);
  }),
  convertFileSrc: (path: string) => path,
}));

const SOON = { timeout: 3000 };
const DRAWN_ANEW_MS = 300;

const filed = (more: Partial<Filed> = {}): Filed => ({
  id: "id-uno",
  file: "uno",
  title: "uno",
  folder: null,
  archived: false,
  away: false,
  ...more,
});

const docs = (one: Filed, open = "uno") => (
  <Docs
    open={open}
    known={[one, filed({ id: "id-dos", file: "dos", title: "dos" })]}
    onKept={() => {}}
    onError={() => {}}
    onDoc={() => {}}
    onFolder={() => {}}
  />
);

const formulaOpen = async (container: HTMLElement) => {
  const frame = await waitFor(() => {
    const found = container.querySelector("iframe");
    expect(found?.srcdoc).toContain("<article");
    return found as HTMLIFrameElement;
  }, SOON);
  const page = frame.contentDocument as Document;
  page.open();
  page.write(frame.srcdoc);
  page.close();
  frame.dispatchEvent(new Event("load"));
  await waitFor(() =>
    expect(page.querySelector(".page")?.getAttribute("contenteditable")).toBe("true"),
  );
  page
    .querySelector("div.math math")
    ?.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, detail: 1 }));
  const area = await waitFor(() => {
    const found = page.querySelector<HTMLTextAreaElement>(".in-place textarea");
    expect(found).not.toBeNull();
    return found as HTMLTextAreaElement;
  });
  area.value = "x^2+1";
  area.dispatchEvent(new Event("input", { bubbles: true }));
};

// Written, or kept on this computer to recover: anywhere but gone.
const holds = (words: string) =>
  JSON.stringify([
    ipc.calls.filter((one) => one.cmd === "doc_write").map((one) => one.args),
    { ...localStorage },
  ]).includes(words);

beforeAll(() => import("../ui/Sheet"), 30000);
beforeEach(() => {
  ipc.calls = [];
  localStorage.clear();
});
afterEach(cleanup);

describe("a formula left open on a document that nobody can write any more", () => {
  const rested = () => act(() => new Promise((done) => setTimeout(done, DRAWN_ANEW_MS)));
  const saved = () =>
    ipc.calls
      .filter((one) => one.cmd === "doc_write" && String(one.args.body).includes("x^2+1"))
      .map((one) => one.args.id);

  it.each([
    ["at once, as the window goes", false, false],
    ["once its words rested, as the window goes", true, false],
    ["at once, for another document", false, true],
    ["once its words rested, for another document", true, true],
  ])("is saved in its own document when it is left %s", async (_, rests, elsewhere) => {
    const view = render(docs(filed()));
    await formulaOpen(view.container);
    if (rests) await rested();

    if (elsewhere) view.rerender(docs(filed(), "dos"));
    else view.unmount();

    await waitFor(() => expect(saved()).toEqual(["uno"]), SOON);
    expect(JSON.stringify({ ...localStorage })).not.toContain("tisty.aside");
  });

  it.each([
    ["at once", false],
    ["once its words rested", true],
  ])("is written in the document as its Markdown is asked for %s", async (_, rests) => {
    const view = render(docs(filed()));
    await formulaOpen(view.container);
    if (rests) await rested();

    fireEvent.keyDown(window, { key: "e", ctrlKey: true });

    await waitFor(() => expect(saved()).toContain("uno"), SOON);
    const editor = view.container.querySelector("iframe")?.contentDocument;
    await waitFor(() =>
      expect(editor?.querySelector(".cm-content")?.textContent).toContain("x^2+1"),
    );
    expect(JSON.stringify({ ...localStorage })).not.toContain("tisty.aside");
  });

  it.each([
    ["is locked", { locked: true }],
    ["is archived", { archived: true, away: true }],
  ])("is not lost when the document %s, though its words were ready to go in", async (_, more) => {
    const view = render(docs(filed()));
    await formulaOpen(view.container);
    await rested();

    view.rerender(docs(filed(more)));

    await waitFor(() => expect(holds("x^2+1")).toBe(true), SOON);
  });
});
