import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Edits } from "../capturing";
import type { List, Task } from "../core";
import { caughtBy } from "../dropped";
import { t } from "../locales";
import CaptureField from "../ui/CaptureField";

const attach = vi.hoisted(() => ({
  calls: [] as string[],
  answer: (name: string): Promise<string> => Promise.resolve(`![${name}](${name})`),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, _args?: unknown, options?: { headers: Record<string, string> }) => {
    if (cmd === "attach_pasted_part") {
      if (options?.headers["x-abort"] === "1") return Promise.resolve("");
      const name = decodeURIComponent(options?.headers["x-name"] ?? "");
      if (options?.headers["x-last"] !== "1") return Promise.resolve("");
      attach.calls.push(name);
      return attach.answer(name);
    }
    if (cmd === "read") return Promise.resolve({ title: "", tags: [], spans: [], offers: [] });
    return Promise.resolve(null);
  },
  convertFileSrc: (path: string) => path,
}));

type Sent = [string, Edits, { described?: string; verbatim?: boolean } | undefined];

let sent: Sent[];
let reply: () => Promise<Task>;
let told: string[];

const show = (holdsFiles?: boolean) =>
  render(
    <CaptureField
      invite="Add a task"
      lists={[] as List[]}
      tags={[]}
      holdsFiles={holdsFiles}
      onCapture={(text, edits, carried) => {
        sent.push([text, edits, carried]);
        return reply();
      }}
      onError={(said) => told.push(said)}
    />,
  );

const pasteFiles = (names: string[], text = "") => {
  const files = names.map((name) => new File(["x"], name, { type: "image/png" }));
  fireEvent.paste(screen.getByRole("textbox"), {
    clipboardData: {
      files,
      getData: (kind: string) => (kind === "text/plain" ? text : ""),
    },
  });
};

const pause = () => act(() => new Promise<void>((done) => setTimeout(done, 30)));

beforeEach(() => {
  sent = [];
  told = [];
  attach.calls = [];
  attach.answer = (name) => Promise.resolve(`![${name}](${name})`);
  reply = () => Promise.resolve({} as Task);
});

describe("a capture field that holds files", () => {
  it("keeps each pasted file at once and shows a chip with a remove button", async () => {
    show(true);

    pasteFiles(["uno.png", "dos.png"]);

    expect(await screen.findByText("uno.png")).toBeTruthy();
    expect(screen.getByText("dos.png")).toBeTruthy();
    expect(attach.calls).toEqual(["uno.png", "dos.png"]);
    expect(screen.getByRole("button", { name: `${t("remove")} uno.png` })).toBeTruthy();
    expect(screen.getByRole("button", { name: `${t("remove")} dos.png` })).toBeTruthy();
  });

  it("drops a removed chip from what is sent", async () => {
    const user = userEvent.setup();
    show(true);
    pasteFiles(["uno.png", "dos.png"]);
    await screen.findByText("dos.png");

    await user.click(screen.getByRole("button", { name: `${t("remove")} uno.png` }));
    expect(screen.queryByText("uno.png")).toBeNull();
    await user.type(screen.getByRole("textbox"), "mine{Enter}");

    await waitFor(() => expect(sent).toHaveLength(1));
    expect(sent[0][2]).toEqual({ described: "![dos.png](dos.png)", verbatim: false });
  });

  it("sends the typed text with the chips as the description, not verbatim", async () => {
    const user = userEvent.setup();
    show(true);
    pasteFiles(["uno.png", "dos.png"]);
    await screen.findByText("dos.png");

    await user.type(screen.getByRole("textbox"), "call mum{Enter}");

    await waitFor(() => expect(sent).toHaveLength(1));
    expect(sent[0][0]).toBe("call mum");
    expect(sent[0][2]).toEqual({
      described: "![uno.png](uno.png)\n\n![dos.png](dos.png)",
      verbatim: false,
    });
  });

  it("titles the task with the first file name when the field is empty", async () => {
    const user = userEvent.setup();
    show(true);
    pasteFiles(["Captura 2026-11-29 a las 10.00.png", "otro.png"]);
    await screen.findByText("otro.png");

    await user.type(screen.getByRole("textbox"), "{Enter}");

    await waitFor(() => expect(sent).toHaveLength(1));
    expect(sent[0][0]).toBe("Captura 2026-11-29 a las 10.00");
    expect(sent[0][1]).toEqual({});
    expect(sent[0][2]?.verbatim).toBe(true);
    expect(sent[0][2]?.described).toContain("![otro.png](otro.png)");
  });

  it("clears the chips once the task is made", async () => {
    const user = userEvent.setup();
    show(true);
    pasteFiles(["uno.png"]);
    await screen.findByText("uno.png");

    await user.type(screen.getByRole("textbox"), "{Enter}");

    await waitFor(() => expect(screen.queryByText("uno.png")).toBeNull());
    expect(screen.queryByRole("button", { name: `${t("remove")} uno.png` })).toBeNull();
  });

  it("keeps the chips and the text when the capture is refused", async () => {
    const user = userEvent.setup();
    reply = () => Promise.reject({ code: "internal" });
    show(true);
    pasteFiles(["uno.png"]);
    await screen.findByText("uno.png");

    await user.type(screen.getByRole("textbox"), "keep me{Enter}");

    await waitFor(() => expect(told).toHaveLength(1));
    expect(screen.getByText("uno.png")).toBeTruthy();
    expect(screen.getByRole<HTMLInputElement>("textbox").value).toBe("keep me");
  });

  it("waits for a file still being kept before sending, and sends it", async () => {
    const user = userEvent.setup();
    let finish: (kept: string) => void = () => {};
    attach.answer = () => new Promise((done) => (finish = done));
    show(true);
    pasteFiles(["lento.png"]);
    await waitFor(() => expect(attach.calls).toEqual(["lento.png"]));

    await user.type(screen.getByRole("textbox"), "soon{Enter}");
    await pause();
    expect(sent).toHaveLength(0);

    await act(async () => finish("![lento.png](lento.png)"));

    await waitFor(() => expect(sent).toHaveLength(1));
    expect(sent[0][2]).toEqual({ described: "![lento.png](lento.png)", verbatim: false });
  });

  it("keeps what was typed after Enter while a file was still being kept", async () => {
    const user = userEvent.setup();
    let finish: (kept: string) => void = () => {};
    let release: (task: Task) => void = () => {};
    attach.answer = () => new Promise((done) => (finish = done));
    reply = () => new Promise((done) => (release = done));
    show(true);
    pasteFiles(["lento.png"]);
    await waitFor(() => expect(attach.calls).toEqual(["lento.png"]));

    await user.type(screen.getByRole("textbox"), "first{Enter}");
    await user.type(screen.getByRole("textbox"), " next");
    await act(async () => finish("![lento.png](lento.png)"));
    await waitFor(() => expect(sent).toHaveLength(1));
    await act(async () => release({} as Task));

    await waitFor(() => expect(screen.queryByText("lento.png")).toBeNull());
    expect(screen.getByRole<HTMLInputElement>("textbox").value).toBe("first next");
  });

  it("sends only the chips held at Enter and keeps one pasted afterwards", async () => {
    const user = userEvent.setup();
    let release: (task: Task) => void = () => {};
    reply = () => new Promise((done) => (release = done));
    show(true);
    pasteFiles(["uno.png"]);
    await screen.findByText("uno.png");

    await user.type(screen.getByRole("textbox"), "{Enter}");
    await waitFor(() => expect(sent).toHaveLength(1));
    pasteFiles(["dos.png"]);
    await screen.findByText("dos.png");
    await act(async () => release({} as Task));

    await waitFor(() => expect(screen.queryByText("uno.png")).toBeNull());
    expect(screen.getByText("dos.png")).toBeTruthy();
    expect(sent[0][2]?.described).toBe("![uno.png](uno.png)");
  });

  it("does not take a file pasted outside the field's form", async () => {
    const { container } = show(true);
    const popovers = container.firstElementChild?.lastElementChild as Element;
    const files = [new File(["x"], "uno.png", { type: "image/png" })];
    const clipboardData = { files, getData: () => "" };

    fireEvent.paste(popovers, { clipboardData });
    fireEvent.paste(container.firstElementChild as Element, { clipboardData });
    fireEvent.paste(document.body, { clipboardData });
    await pause();

    expect(attach.calls).toEqual([]);
    expect(screen.queryByText("uno.png")).toBeNull();
  });

  it("ignores a second Enter while one is in flight", async () => {
    const user = userEvent.setup();
    let release: (task: Task) => void = () => {};
    reply = () => new Promise((done) => (release = done));
    show(true);
    pasteFiles(["uno.png"]);
    await screen.findByText("uno.png");

    await user.type(screen.getByRole("textbox"), "{Enter}{Enter}");
    await waitFor(() => expect(sent).toHaveLength(1));
    await act(async () => release({} as Task));

    await waitFor(() => expect(screen.queryByText("uno.png")).toBeNull());
    expect(sent).toHaveLength(1);
  });

  it("leaves a paste that carries words to the field", async () => {
    show(true);

    pasteFiles(["uno.png"], "some words");
    await pause();

    expect(attach.calls).toEqual([]);
    expect(screen.queryByText("uno.png")).toBeNull();
  });

  it("shows a chip for a file dropped on it, and sends it", async () => {
    const user = userEvent.setup();
    show(true);
    const box = document.querySelector("[data-catches-files]") as Element;

    let landed: boolean | undefined;
    act(() => {
      landed = caughtBy(box)?.("![caida.png](caida.png)");
    });

    expect(landed).toBe(true);
    expect(await screen.findByText("caida.png")).toBeTruthy();
    await user.type(screen.getByRole("textbox"), "{Enter}");
    await waitFor(() => expect(sent).toHaveLength(1));
    expect(sent[0][0]).toBe("caida");
    expect(sent[0][2]).toEqual({ described: "![caida.png](caida.png)", verbatim: true });
  });

  it("sends nothing carried when no file is held", async () => {
    const user = userEvent.setup();
    show(true);

    await user.type(screen.getByRole("textbox"), "plain{Enter}");

    await waitFor(() => expect(sent).toHaveLength(1));
    expect(sent[0][2]).toBeUndefined();
  });
});

describe("a capture field that does not hold files", () => {
  it("does nothing with pasted files and sends no carried part", async () => {
    const user = userEvent.setup();
    show();

    pasteFiles(["uno.png"]);
    await pause();
    await user.type(screen.getByRole("textbox"), "plain{Enter}");

    await waitFor(() => expect(sent).toHaveLength(1));
    expect(attach.calls).toEqual([]);
    expect(screen.queryByText("uno.png")).toBeNull();
    expect(sent[0][2]).toBeUndefined();
    expect(document.querySelector("[data-catches-files]")).toBeNull();
  });
});
