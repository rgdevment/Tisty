import { render, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Task } from "../core";
import { leftUnsaved } from "../saving";
import TaskWords from "../ui/TaskWords";

const bodyOf = (name: string) => `# ${name}\n\n\`\`\`math\nx^2\n\`\`\`\n`;
const DRAWN =
  '<h1 data-at="0-6"><span data-src="2-5">uno</span></h1>' +
  '<div class="math" data-at="7-26"><math><mi>x</mi></math></div>';

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  made: true,
  unread: false,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "task_doc_open")
      return Promise.resolve({
        file: ipc.made ? `t_${args.id}-0001` : "",
        body: bodyOf(String(args.id)),
        held: false,
      });
    if (cmd === "task_step_dates") return Promise.resolve([]);
    if (cmd === "piece_in_place") return Promise.resolve("x^2\n");
    if (cmd === "task_doc_make") return Promise.resolve(`t_${args.id}-0001`);
    if (cmd === "piece_put_back" && ipc.unread) return Promise.resolve(null);
    if (cmd === "piece_put_back")
      return Promise.resolve(String(args.text).replace("x^2", String(args.now).trim()));
    if (cmd === "doc_drawn" || cmd === "doc_placed")
      return Promise.resolve(new TextEncoder().encode(DRAWN).buffer);
    return Promise.resolve(null);
  },
  convertFileSrc: (path: string) => path,
}));

const SOON = { timeout: 3000 };

const task = (id: string) => ({ id, title: id, status: "open" }) as unknown as Task;

const written = () =>
  ipc.calls
    .filter((one) => one.cmd === "doc_write")
    .map((one) => ({ id: one.args.id, body: one.args.body }));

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

const page = (id: string) => (
  <TaskWords key={id} task={task(id)} onSettle={() => Promise.resolve(null)} onError={() => {}} />
);
const SAVED = [{ id: "t_uno-0001", body: bodyOf("uno").replace("x^2", "x^2+1") }];

beforeEach(() => {
  ipc.calls = [];
  ipc.made = true;
  ipc.unread = false;
  localStorage.clear();
});

describe("a formula left open on a task's page", () => {
  it("is saved in its own page as another task comes in", async () => {
    const view = render(page("uno"));
    await formulaOpen(view.container);

    view.rerender(page("dos"));

    await waitFor(() => expect(written()).toEqual(SAVED), SOON);
  });

  it("is saved in its own page as the task is left", async () => {
    const view = render(page("uno"));
    await formulaOpen(view.container);

    view.unmount();

    await waitFor(() => expect(written()).toEqual(SAVED), SOON);
  });

  it("is saved in its own page as Tisty closes", async () => {
    const view = render(page("uno"));
    await formulaOpen(view.container);

    expect(await leftUnsaved()).toBe(false);

    expect(written()).toEqual(SAVED);
  });

  it("is kept to recover when it reads wrong, though the page had no file when the task was opened", async () => {
    ipc.made = false;
    ipc.unread = true;
    const view = render(page("uno"));
    await formulaOpen(view.container);

    view.unmount();

    await waitFor(() => expect(JSON.stringify({ ...localStorage })).toContain("x^2+1"), SOON);
  });
});
