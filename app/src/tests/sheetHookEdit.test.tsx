import { render, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import Sheet from "../ui/Sheet";

const ipc = vi.hoisted(() => ({
  asked: [] as string[],
  placedHeld: null as Promise<void> | null,
}));

const HOOK =
  "---\nagent: global/hook/guardian.sh\ntitle: guardian.sh\nhook-event: before-tool\n---\n```sh\n#!/bin/sh\nexit 0\n```\n";
const HOOK_DRAWN = '<p data-at="0-4"><span data-src="0-4">exit</span></p>';

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    if (cmd === "doc_drawn" || cmd === "doc_placed") {
      ipc.asked.push(cmd);
      const drawn = new TextEncoder().encode(HOOK_DRAWN).buffer;
      const held = cmd === "doc_placed" ? ipc.placedHeld : null;
      return held ? held.then(() => drawn) : Promise.resolve(drawn);
    }
    if (cmd === "mends_in") return Promise.resolve([]);
    return Promise.resolve(null);
  },
  convertFileSrc: (path: string) => path,
}));

const framed = async (container: HTMLElement) => {
  const frameNow = () => container.querySelector("iframe");
  await waitFor(() => expect(frameNow()?.srcdoc ?? "").toContain("<article"));
  return frameNow();
};

const loaded = async (container: HTMLElement, frame = framed(container)) => {
  const held = await frame;
  const page = held?.contentDocument as Document;
  page.open();
  page.write(held?.srcdoc ?? "");
  page.close();
  held?.dispatchEvent(new Event("load"));
  return page;
};

const hooked = (editing: boolean) => (
  <Sheet
    onAside={() => {}}
    file="a3f1-0009"
    value={HOOK}
    label="guardian.sh"
    agent
    reading={!editing}
    view={{ markdown: editing, onTurn: () => {} }}
    onWrite={() => {}}
  />
);

beforeEach(() => {
  ipc.asked = [];
  ipc.placedHeld = null;
});

describe("an agent's file whose words stay the same when it opens for editing", () => {
  it("keeps the Markdown view open once the page is drawn again to be written on", async () => {
    const view = render(hooked(false));
    const page = await loaded(view.container);
    await waitFor(() => expect(ipc.asked).toEqual(["doc_drawn"]));
    view.rerender(hooked(true));
    await waitFor(() => expect(ipc.asked).toEqual(["doc_drawn", "doc_placed"]));
    await waitFor(() => expect(page.querySelector(".cm-editor")).not.toBeNull());
    await new Promise((done) => setTimeout(done, 300));
    expect(page.querySelector(".cm-editor")).not.toBeNull();
    expect(page.querySelector(".cm-content")?.textContent).toContain("hook-event: before-tool");
  });

  it("keeps it open when Edit comes before the first page has loaded", async () => {
    let release: () => void = () => {};
    ipc.placedHeld = new Promise<void>((done) => {
      release = () => done();
    });
    const view = render(hooked(false));
    const frame = await framed(view.container);
    view.rerender(hooked(true));
    await waitFor(() => expect(ipc.asked).toEqual(["doc_drawn", "doc_placed"]));
    const page = await loaded(view.container, Promise.resolve(frame));
    await new Promise((done) => setTimeout(done, 100));
    release();
    await waitFor(() => expect(page.querySelector(".cm-editor")).not.toBeNull());
    await new Promise((done) => setTimeout(done, 300));
    expect(page.querySelector(".cm-editor")).not.toBeNull();
    expect(page.querySelector(".cm-content")?.textContent).toContain("hook-event: before-tool");
  });
});
