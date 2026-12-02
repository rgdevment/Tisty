import { render, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import Sheet from "../ui/Sheet";

const ipc = vi.hoisted(() => ({ asked: [] as string[] }));

const HOOK =
  "---\nagent: global/hook/guardian.sh\ntitle: guardian.sh\nhook-event: before-tool\n---\n```sh\n#!/bin/sh\nexit 0\n```\n";
const HOOK_DRAWN = '<p data-at="0-4"><span data-src="0-4">exit</span></p>';

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    if (cmd === "doc_drawn" || cmd === "doc_placed") {
      ipc.asked.push(cmd);
      return Promise.resolve(new TextEncoder().encode(HOOK_DRAWN).buffer);
    }
    if (cmd === "mends_in") return Promise.resolve([]);
    return Promise.resolve(null);
  },
  convertFileSrc: (path: string) => path,
}));

const loaded = async (container: HTMLElement) => {
  const frameNow = () => container.querySelector("iframe");
  await waitFor(() => expect(frameNow()?.srcdoc ?? "").toContain("<article"));
  const frame = frameNow();
  const page = frame?.contentDocument as Document;
  page.open();
  page.write(frame?.srcdoc ?? "");
  page.close();
  frame?.dispatchEvent(new Event("load"));
  return page;
};

beforeEach(() => {
  ipc.asked = [];
});

describe("an agent's file whose words stay the same when it opens for editing", () => {
  it("keeps the Markdown view open once the page is drawn again to be written on", async () => {
    const sheet = (editing: boolean) => (
      <Sheet
        file="a3f1-0009"
        value={HOOK}
        label="guardian.sh"
        agent
        reading={!editing}
        view={{ markdown: editing, onTurn: () => {} }}
        onWrite={() => {}}
      />
    );
    const view = render(sheet(false));
    const page = await loaded(view.container);
    await waitFor(() => expect(ipc.asked).toEqual(["doc_drawn"]));
    view.rerender(sheet(true));
    await waitFor(() => expect(ipc.asked).toEqual(["doc_drawn", "doc_placed"]));
    await waitFor(() => expect(page.querySelector(".cm-editor")).not.toBeNull());
    await new Promise((done) => setTimeout(done, 300));
    expect(page.querySelector(".cm-editor")).not.toBeNull();
    expect(page.querySelector(".cm-content")?.textContent).toContain("hook-event: before-tool");
  });
});
