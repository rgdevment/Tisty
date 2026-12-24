import { undo } from "@codemirror/commands";
import { EditorView } from "@codemirror/view";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach, expect, it, vi } from "vitest";
import type { Filed, Task } from "../core";
import { taskKey } from "../drafts";
import { setAsideToo } from "../keptAside";
import { t } from "../locales";
import Docs from "../ui/Docs";
import TaskWords from "../ui/TaskWords";

const LATER = "# uno\n\nNow\n";
const ASIDE = "# uno\n\nOlder, and mine\n";

const drawnOf = (body: string) => {
  const words = body.split("\n")[2] ?? "";
  const span = `7-${7 + words.length}`;
  return `<h1 data-at="0-5"><span data-src="2-5">uno</span></h1><p data-at="${span}"><span data-src="${span}">${words}</span></p>`;
};

const ipc = vi.hoisted(() => ({ shown: "" }));

vi.mock("../desk", async (real) => ({
  ...(await real<typeof import("../desk")>()),
  useDesk: () => ({ papersChanged: () => {} }),
  useDeskActs: () => ({ papersChanged: () => {} }),
}));
vi.mock("@tauri-apps/api/core", async () => ({
  invoke: (await import("./opened")).opening((cmd: string, args?: Record<string, unknown>) => {
    if (cmd === "doc_read") return Promise.resolve(LATER);
    if (cmd === "task_doc_open")
      return Promise.resolve({ file: "t_uno-0001", body: LATER, held: false });
    if (cmd === "task_step_dates") return Promise.resolve([]);
    if (cmd === "doc_drawn" || cmd === "doc_placed") {
      ipc.shown = String(args?.body);
      return Promise.resolve(new TextEncoder().encode(drawnOf(ipc.shown)).buffer);
    }
    return Promise.resolve(null);
  }),
  convertFileSrc: (path: string) => path,
}));

const SOON = { timeout: 3000 };
const uno: Filed = {
  id: "id-uno",
  file: "uno",
  title: "uno",
  folder: null,
  archived: false,
  away: false,
};
const task = { id: "uno", title: "uno", status: "open" } as unknown as Task;
const none = () => {};

const pageOf = async (container: HTMLElement) => {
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
  return page;
};

const putBack = async (key: string) => {
  act(() => setAsideToo(key, ASIDE));
  fireEvent.click(await screen.findByRole("button", { name: t("asideRecover") }));
  fireEvent.click(await screen.findByRole("button", { name: t("asidePutBack") }));
};

const undone = (page: Document) =>
  act(() => {
    page
      .querySelector(".page")
      ?.dispatchEvent(
        new KeyboardEvent("keydown", { key: "z", ctrlKey: true, bubbles: true, cancelable: true }),
      );
  });

beforeAll(() => import("../ui/Sheet"), 30000);
beforeEach(() => {
  ipc.shown = "";
  localStorage.clear();
});
afterEach(cleanup);

const shownIn = {
  "a document": [
    "uno",
    <Docs
      key="doc"
      open="uno"
      known={[uno]}
      onKept={none}
      onError={none}
      onDoc={none}
      onFolder={none}
    />,
  ],
  "a task's page": [
    taskKey("uno"),
    <TaskWords key="task" task={task} onSettle={() => Promise.resolve(null)} onError={none} />,
  ],
} as const;

it.each(Object.entries(shownIn))(
  "gives back what was written since in %s, when words kept aside are put back and undone",
  async (_, [key, shown]) => {
    const { container } = render(shown);
    const page = await pageOf(container);

    await putBack(key);
    await waitFor(() => expect(ipc.shown).toBe(ASIDE), SOON);

    undone(page);
    await waitFor(() => expect(ipc.shown).toBe(LATER), SOON);
  },
);

it("gives it back in the Markdown view too", async () => {
  const { container } = render(shownIn["a document"][1]);
  const page = await pageOf(container);
  fireEvent.keyDown(window, { key: "e", ctrlKey: true });
  const editor = await waitFor(() => {
    const found = page.querySelector<HTMLElement>(".cm-editor");
    const view = found && EditorView.findFromDOM(found);
    expect(view).toBeTruthy();
    return view as EditorView;
  }, SOON);

  await putBack("uno");
  await waitFor(() => expect(editor.state.sliceDoc()).toBe(ASIDE.trimEnd()), SOON);

  act(() => void undo(editor));
  expect(editor.state.sliceDoc()).toBe(LATER.trimEnd());
});
