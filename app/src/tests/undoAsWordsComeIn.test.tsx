import { act, render, waitFor } from "@testing-library/react";
import { useLayoutEffect, useState } from "react";
import { expect, it, vi } from "vitest";
import Sheet from "../ui/Sheet";

const BODY = "# Compras\n\nleche\n\npan\n";

const drawnOf = (body: string) => {
  let at = 0;
  return body
    .trimEnd()
    .split("\n\n")
    .map((words) => {
      const from = at;
      at += words.length + 2;
      const lead = words.startsWith("# ") ? 2 : 0;
      const tag = lead ? "h1" : "p";
      const end = from + words.length;
      return `<${tag} data-at="${from}-${end + 1}"><span data-src="${from + lead}-${end}">${words.slice(lead)}</span></${tag}>`;
    })
    .join("");
};

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: { body?: string }) =>
    cmd === "doc_drawn" || cmd === "doc_placed"
      ? Promise.resolve(new TextEncoder().encode(drawnOf(args.body ?? "")).buffer)
      : Promise.resolve(null),
  convertFileSrc: (path: string) => path,
}));

const loaded = async (container: HTMLElement) => {
  const frame = await waitFor(
    () => {
      const found = container.querySelector("iframe");
      expect(found?.srcdoc ?? "").toContain("<article");
      return found as HTMLIFrameElement;
    },
    { timeout: 3000 },
  );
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

const typed = (page: Document, data: string) => {
  const event = new InputEvent("beforeinput", {
    inputType: "insertText",
    data,
    bubbles: true,
    cancelable: true,
  });
  Object.defineProperty(event, "getTargetRanges", { value: () => [] });
  page.querySelector(".page")?.dispatchEvent(event);
};

const undone = (page: Document) =>
  page
    .querySelector(".page")
    ?.dispatchEvent(
      new KeyboardEvent("keydown", { key: "z", ctrlKey: true, bubbles: true, cancelable: true }),
    );

type Desk = { now: string; comes: (text: string) => void; asTheyCome: (() => void) | null };

const Held = ({ desk }: { desk: Desk }) => {
  const [value, setValue] = useState(BODY);
  desk.comes = setValue;
  // After the words are on the sheet and before anything that waits for the screen: the moment a key can take.
  useLayoutEffect(() => {
    const due = value.includes("agua") ? desk.asTheyCome : null;
    if (due) desk.asTheyCome = null;
    due?.();
  }, [value, desk]);
  const wrote = (text: string) => {
    desk.now = text;
    setValue(text);
  };
  return (
    <Sheet onAside={() => {}} file="compras.md" value={value} label="Compras" onWrite={wrote} />
  );
};

it("walks back every key typed, also one heard just as another writer's words come in", async () => {
  const desk: Desk = { now: BODY, comes: () => {}, asTheyCome: null };
  const view = render(<Held desk={desk} />);
  const page = await loaded(view.container);
  page.getSelection()?.collapse(page.querySelector('[data-src="11-16"]')?.firstChild ?? null, 5);
  act(() => typed(page, "x"));
  expect(desk.now).toBe("# Compras\n\nlechex\n\npan\n");

  desk.asTheyCome = () => typed(page, "y");
  act(() => desk.comes("# Compras\n\nlechex\n\npan y agua\n"));
  expect(desk.now).toBe("# Compras\n\nlechexy\n\npan y agua\n");

  act(() => undone(page));
  act(() => undone(page));
  expect(desk.now).toBe("# Compras\n\nleche\n\npan y agua\n");
});
