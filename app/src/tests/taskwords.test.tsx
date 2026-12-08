import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { useEffect } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Task } from "../core";
import { t } from "../locales";
import TaskWords from "../ui/TaskWords";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  doc: null as unknown,
  moved: false,
  woven: true,
  keeps: false,
  held: 0,
  weaving: undefined as (() => void) | undefined,
  opening: undefined as ((doc: unknown) => void) | null | undefined,
  mounts: 0,
  sheets: [] as {
    file?: string;
    value: string;
    reading?: boolean;
    inline?: boolean;
    onWrite: (text: string) => void;
    onSettle?: (before: string, now: string) => void;
  }[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "task_doc_open" && ipc.opening === null)
      return new Promise((done) => {
        ipc.opening = done;
      });
    if (cmd === "task_doc_open") return Promise.resolve(ipc.doc);
    if (cmd === "task_step_dates") return Promise.resolve([]);
    if (cmd === "doc_write" && ipc.held > 0) {
      ipc.held -= 1;
      return Promise.reject({ code: "documentHeldOpen" });
    }
    if (cmd === "doc_write" && ipc.moved && !args.anyway) {
      return Promise.reject({ code: "documentMoved", name: "t_one-0001" });
    }
    if (cmd === "task_doc_merge" && args.prefer === "mine") {
      ipc.doc = { ...(ipc.doc as object), body: args.mine };
      return Promise.resolve(true);
    }
    if (cmd === "task_doc_merge") {
      ipc.weaving?.();
      return Promise.resolve(ipc.woven);
    }
    if (cmd === "doc_write" && (args.anyway || ipc.keeps))
      ipc.doc = { ...(ipc.doc as object), body: args.body };
    if (cmd === "task_doc_make") {
      ipc.doc = { file: "t_one-0001", body: "Words it held.\n", held: false };
      return Promise.resolve("t_one-0001");
    }
    return Promise.resolve({ id: String(args?.id ?? ""), title: "" });
  },
}));

vi.mock("../ui/Sheet", () => ({
  default: (props: (typeof ipc.sheets)[number]) => {
    ipc.sheets.push(props);
    useEffect(() => {
      ipc.mounts += 1;
    }, []);
    return <p>{`sheet:${props.value}`}</p>;
  },
}));

const task = (status: Task["status"] = "open") =>
  ({ id: "one", title: "Rina's booster", status }) as unknown as Task;

const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);
const settle = () => new Promise((ready) => setTimeout(ready, 0));

beforeEach(() => {
  ipc.calls = [];
  ipc.doc = null;
  ipc.moved = false;
  ipc.woven = true;
  ipc.keeps = false;
  ipc.held = 0;
  ipc.weaving = undefined;
  ipc.opening = undefined;
  ipc.mounts = 0;
  ipc.sheets = [];
});

describe("an open task", () => {
  it("reads as its template until written, and its first words make the document", async () => {
    ipc.doc = { file: "", body: "Template.\n", held: false };
    const settled: [string, string][] = [];
    render(
      <TaskWords
        task={task()}
        onSettle={(before, now) => Promise.resolve(settled.push([before, now]) > 0 ? null : "x")}
      />,
    );

    await screen.findByText("sheet:Template.");
    expect(sent("task_doc_open")[0].args).toEqual({ id: "one" });
    expect(sent("task_doc_make")).toHaveLength(0);

    const sheet = ipc.sheets[ipc.sheets.length - 1];
    sheet.onWrite("Mine.\n");
    sheet.onSettle?.("Template.\n", "Mine.\n");
    await waitFor(() => expect(settled).toHaveLength(1));
    expect(sent("task_doc_make")).toEqual([
      {
        cmd: "task_doc_make",
        args: { id: "one", body: "Mine.\n" },
      },
    ]);
  });

  it("is not made again once it has its document", async () => {
    ipc.doc = { file: "t_one-0001", body: "words\n", held: false };
    render(<TaskWords task={task()} />);

    await screen.findByText("sheet:words");
    expect(sent("task_doc_make")).toHaveLength(0);
  });

  it("takes an answer that is no document as none, and makes nothing", async () => {
    ipc.doc = { id: "one", title: "Rina's booster" };
    render(<TaskWords task={task()} />);

    await waitFor(() => expect(sent("task_doc_open")).toHaveLength(1));
    await settle();
    expect(sent("task_doc_make")).toHaveLength(0);
    expect(ipc.sheets).toHaveLength(0);
  });
});

describe("a closed task", () => {
  it("gets no document it never had", async () => {
    render(<TaskWords task={task("done")} />);
    await waitFor(() => expect(sent("task_doc_open")).toHaveLength(1));
    await settle();

    expect(sent("task_doc_make")).toHaveLength(0);
    expect(ipc.sheets).toHaveLength(0);
  });
});

describe("a task with its document", () => {
  it("writes what changed once the typing settles, and hands each settled change on", async () => {
    ipc.doc = { file: "t_one-0001", body: "- [ ] uno\n", held: false };
    const settled: [string, string][] = [];
    render(
      <TaskWords
        task={task()}
        onSettle={(before, now) =>
          Promise.resolve(settled.push([before, now]) > 0 ? null : "failed")
        }
      />,
    );

    await screen.findByText("sheet:- [ ] uno");
    const sheet = ipc.sheets[ipc.sheets.length - 1];
    expect(sheet.file).toBe("t_one-0001");
    expect(sheet.reading).toBe(false);
    expect(sheet.inline).toBe(true);

    sheet.onWrite("- [x] uno\n");
    sheet.onSettle?.("- [ ] uno\n", "- [x] uno\n");
    await waitFor(() => expect(settled).toEqual([["- [ ] uno\n", "- [x] uno\n"]]));
    expect(sent("doc_write")).toHaveLength(0);

    await waitFor(
      () =>
        expect(sent("doc_write")).toEqual([
          { cmd: "doc_write", args: { id: "t_one-0001", body: "- [x] uno\n", anyway: undefined } },
        ]),
      { timeout: 2000 },
    );
  });

  it("is only read while it is held, and tells no changes", async () => {
    ipc.doc = { file: "t_one-0001", body: "words\n", held: true };
    render(<TaskWords task={task()} onSettle={() => Promise.resolve(null)} />);

    await screen.findByText("sheet:words");
    const sheet = ipc.sheets[ipc.sheets.length - 1];
    expect(sheet.reading).toBe(true);
    expect(sheet.onSettle).toBeUndefined();
  });
});

describe("a task document changed on disk meanwhile", () => {
  it("weaves what was typed into what moved on and reads the page again", async () => {
    ipc.doc = { file: "t_one-0001", body: "mine\n", held: false };
    const failed = vi.fn();
    render(<TaskWords task={task()} onError={failed} />);
    await screen.findByText("sheet:mine");

    ipc.moved = true;
    ipc.doc = { file: "t_one-0001", body: "theirs\nmine, edited\n", held: false };
    ipc.sheets[ipc.sheets.length - 1].onWrite("mine, edited\n");

    expect(
      await screen.findByText("sheet:theirs mine, edited", {}, { timeout: 2000 }),
    ).toBeTruthy();
    expect(sent("task_doc_merge")).toEqual([
      { cmd: "task_doc_merge", args: { id: "one", base: "mine\n", mine: "mine, edited\n" } },
    ]);
    expect(failed).not.toHaveBeenCalled();
  });

  it("weaves again what was typed while the first weave was out, so none of it is lost", async () => {
    ipc.doc = { file: "t_one-0001", body: "mine\n", held: false };
    render(<TaskWords task={task()} />);
    await screen.findByText("sheet:mine");

    ipc.moved = true;
    ipc.doc = { file: "t_one-0001", body: "theirs\nmine, edited, more\n", held: false };
    const sheet = ipc.sheets[ipc.sheets.length - 1];
    ipc.weaving = () => {
      ipc.weaving = undefined;
      sheet.onWrite("mine, edited, more\n");
    };
    sheet.onWrite("mine, edited\n");

    expect(
      await screen.findByText("sheet:theirs mine, edited, more", {}, { timeout: 2000 }),
    ).toBeTruthy();
    expect(sent("task_doc_merge").map((one) => one.args)).toEqual([
      { id: "one", base: "mine\n", mine: "mine, edited\n" },
      { id: "one", base: "mine, edited\n", mine: "mine, edited, more\n" },
    ]);
  });

  it("keeps what was typed until the person chooses when the two cannot be woven", async () => {
    ipc.doc = { file: "t_one-0001", body: "mine\n", held: false };
    render(<TaskWords task={task()} />);
    await screen.findByText("sheet:mine");

    ipc.moved = true;
    ipc.woven = false;
    ipc.doc = { file: "t_one-0001", body: "theirs\n", held: false };
    ipc.sheets[ipc.sheets.length - 1].onWrite("mine, edited\n");

    fireEvent.click(await screen.findByText(t("clashSave"), {}, { timeout: 2000 }));

    await waitFor(() =>
      expect(sent("task_doc_merge").map((one) => one.args)).toContainEqual({
        id: "one",
        base: "mine\n",
        mine: "mine, edited\n",
        prefer: "mine",
      }),
    );
    expect(await screen.findByText("sheet:mine, edited")).toBeTruthy();
  });
});

describe("a settle that failed", () => {
  it("hands its text before to the next one, so no line goes unlearnt", async () => {
    ipc.doc = { file: "t_one-0001", body: "a\n", held: false };
    const asked: [string, string][] = [];
    let answer: string | null = "failed";
    render(
      <TaskWords
        task={task()}
        onSettle={(before, now) => {
          asked.push([before, now]);
          return Promise.resolve(answer);
        }}
      />,
    );
    await screen.findByText("sheet:a");
    const sheet = ipc.sheets[ipc.sheets.length - 1];

    sheet.onSettle?.("a\n", "b\n");
    await waitFor(() => expect(asked).toHaveLength(1));
    answer = null;
    sheet.onSettle?.("b\n", "c\n");
    await waitFor(() => expect(asked).toHaveLength(2));
    sheet.onSettle?.("c\n", "d\n");
    await waitFor(() => expect(asked).toHaveLength(3));

    expect(asked).toEqual([
      ["a\n", "b\n"],
      ["a\n", "c\n"],
      ["c\n", "d\n"],
    ]);
  });

  it("lets the next ones wait for it, so none weighs the same old text twice", async () => {
    ipc.doc = { file: "t_one-0001", body: "a\n", held: false };
    const asked: [string, string][] = [];
    const answers: (string | null)[] = ["failed", null, null];
    render(
      <TaskWords
        task={task()}
        onSettle={(before, now) => {
          asked.push([before, now]);
          return Promise.resolve(answers.shift() ?? null);
        }}
      />,
    );
    await screen.findByText("sheet:a");
    const sheet = ipc.sheets[ipc.sheets.length - 1];

    sheet.onSettle?.("a\n", "b\n");
    sheet.onSettle?.("b\n", "c\n");
    sheet.onSettle?.("c\n", "d\n");
    await waitFor(() => expect(asked).toHaveLength(3));

    expect(asked).toEqual([
      ["a\n", "b\n"],
      ["a\n", "c\n"],
      ["c\n", "d\n"],
    ]);
  });
});

describe("steps an agent ticks while the task is open", () => {
  const stepping = (done: boolean) =>
    ({
      ...task(),
      steps: [{ id: "s1", text: "Pay the fee", done, order: "a0" }],
      volume: { steps: 1, steps_done: done ? 1 : 0 },
    }) as unknown as Task;
  const opened = () => sent("task_doc_open").length;
  const shown = () => ipc.sheets[ipc.sheets.length - 1]?.value;
  const saving = () => Promise.resolve(null);

  it("show their boxes ticked at once, with no word from the person", async () => {
    ipc.doc = { file: "t_one-0001", body: "- [ ] Pay the fee\n", held: false };
    const { rerender } = render(<TaskWords task={stepping(false)} />);
    await waitFor(() => expect(opened()).toBe(1));

    ipc.doc = { file: "t_one-0001", body: "- [x] Pay the fee\n", held: false };
    rerender(<TaskWords task={stepping(true)} />);

    await waitFor(() => expect(shown()).toBe("- [x] Pay the fee\n"));
    expect(ipc.mounts).toBe(1);
  });

  it("show them ticked on a task whose page is still its template", async () => {
    ipc.doc = { file: "", body: "## Steps\n- [ ] Pay the fee\n", held: false };
    const { rerender } = render(<TaskWords task={stepping(false)} />);
    await waitFor(() => expect(opened()).toBe(1));

    ipc.doc = { file: "", body: "## Steps\n- [x] Pay the fee\n", held: false };
    rerender(<TaskWords task={stepping(true)} />);

    await waitFor(() => expect(shown()).toBe("## Steps\n- [x] Pay the fee\n"));
  });

  it("write into the page an agent's tick made, instead of making a second one", async () => {
    ipc.keeps = true;
    ipc.doc = { file: "", body: "## Steps\n- [ ] Pay the fee\n", held: false };
    const { rerender } = render(<TaskWords task={stepping(false)} onSettle={saving} />);
    await waitFor(() => expect(opened()).toBe(1));

    ipc.doc = { file: "t_one-0001", body: "## Steps\n- [x] Pay the fee\n", held: false };
    rerender(<TaskWords task={stepping(true)} onSettle={saving} />);
    await waitFor(() => expect(shown()).toBe("## Steps\n- [x] Pay the fee\n"));
    const typing = "## Steps\n- [x] Pay the fee\nPaid at the window.\n";
    ipc.sheets[ipc.sheets.length - 1].onWrite(typing);

    await waitFor(() => expect(sent("doc_write")).toHaveLength(1), { timeout: 3000 });
    expect(sent("doc_write")[0].args).toMatchObject({ id: "t_one-0001", body: typing });
    expect(sent("task_doc_make")).toHaveLength(0);
    expect(ipc.mounts).toBe(1);
  });

  it("save what was being typed before the page is read again", async () => {
    ipc.keeps = true;
    ipc.doc = { file: "t_one-0001", body: "- [ ] Pay the fee\n", held: false };
    const { rerender } = render(<TaskWords task={stepping(false)} onSettle={saving} />);
    await waitFor(() => expect(opened()).toBe(1));
    const typing = "- [ ] Pay the fee\nThe registry wants the old one too.\n";
    ipc.sheets[ipc.sheets.length - 1].onWrite(typing);

    rerender(<TaskWords task={stepping(true)} onSettle={saving} />);

    await waitFor(() => expect(opened()).toBe(2));
    const order = ipc.calls.map((one) => one.cmd);
    expect(order.indexOf("doc_write")).toBeGreaterThan(-1);
    expect(order.indexOf("doc_write")).toBeLessThan(order.lastIndexOf("task_doc_open"));
    expect((ipc.doc as { body: string }).body).toBe(typing);
  });

  it("weave what was typed while the page was read, so neither the tick nor the letters are lost", async () => {
    ipc.keeps = true;
    ipc.doc = { file: "t_one-0001", body: "- [ ] Pay the fee\n", held: false };
    const { rerender } = render(<TaskWords task={stepping(false)} onSettle={saving} />);
    await waitFor(() => expect(opened()).toBe(1));

    ipc.opening = null;
    rerender(<TaskWords task={stepping(true)} onSettle={saving} />);
    await waitFor(() => expect(ipc.opening).toBeTypeOf("function"));
    const typing = "- [ ] Pay the fee\nAnd the stamp.\n";
    ipc.sheets[ipc.sheets.length - 1].onWrite(typing);
    const arrive = ipc.opening as unknown as (doc: unknown) => void;
    arrive({ file: "t_one-0001", body: "- [x] Pay the fee\n", held: false });

    await waitFor(() => expect(sent("task_doc_merge")).toHaveLength(1));
    expect(sent("task_doc_merge")[0].args).toMatchObject({
      base: "- [ ] Pay the fee\n",
      mine: typing,
    });
    expect(sent("doc_write")).toHaveLength(0);
  });

  it("leave the page mounted when the disk holds what it already shows", async () => {
    ipc.keeps = true;
    ipc.doc = { file: "t_one-0001", body: "- [ ] Pay the fee\n", held: false };
    const { rerender } = render(<TaskWords task={stepping(false)} onSettle={saving} />);
    await waitFor(() => expect(opened()).toBe(1));
    ipc.sheets[ipc.sheets.length - 1].onWrite("- [x] Pay the fee\n");

    rerender(<TaskWords task={stepping(true)} onSettle={saving} />);

    await waitFor(() => expect(opened()).toBe(2));
    await settle();
    expect(ipc.mounts).toBe(1);
    expect(shown()).toBe("- [x] Pay the fee\n");
  });
});

describe("a task page another program holds open", () => {
  it("is tried again on its own after 1s and 2s, and said only once", async () => {
    ipc.doc = { file: "t_one-0001", body: "a\n", held: false };
    ipc.held = 2;
    ipc.keeps = true;
    const failed = vi.fn();
    render(<TaskWords task={task()} onError={failed} />);
    await screen.findByText("sheet:a");

    ipc.sheets[ipc.sheets.length - 1].onWrite("b\n");
    await waitFor(() => expect(sent("doc_write")).toHaveLength(1), { timeout: 3000 });
    await vi.advanceTimersByTimeAsync(1200);
    await waitFor(() => expect(sent("doc_write")).toHaveLength(2));
    await vi.advanceTimersByTimeAsync(2200);

    await waitFor(() => expect(sent("doc_write")).toHaveLength(3));
    expect(sent("doc_write").every((one) => one.args.body === "b\n")).toBe(true);
    expect((ipc.doc as { body: string }).body).toBe("b\n");
    expect(failed).toHaveBeenCalledTimes(1);
    expect((failed.mock.calls[0][0] as { code: string }).code).toBe("documentHeldOpen");
    await vi.advanceTimersByTimeAsync(30_000);
    expect(sent("doc_write")).toHaveLength(3);
  });
});

describe("the sheet a task opens on", () => {
  it("comes with the task's words, and until then the page keeps its place", async () => {
    const arriving: ((sheet: { default: () => string }) => void)[] = [];
    vi.doMock(
      "../ui/Sheet",
      () =>
        new Promise<{ default: () => string }>((resolve) => {
          arriving.push(resolve);
        }),
    );
    vi.resetModules();
    const { default: Fresh } = await import("../ui/TaskWords");
    ipc.doc = { file: "t_one-0001", body: "Words it held.\n", held: false };

    render(<Fresh task={task()} />);

    await waitFor(() => expect(arriving).toHaveLength(1));
    await waitFor(() => expect(sent("task_doc_open")).toHaveLength(1));
    await settle();
    expect(screen.queryByText("the sheet")).toBeNull();
    expect(document.querySelector(".task-words.relative")).not.toBeNull();

    arriving[0]({ default: () => "the sheet" });

    expect(await screen.findByText("the sheet")).toBeTruthy();
    expect(document.querySelector(".task-words.relative")).toBeNull();
    vi.doUnmock("../ui/Sheet");
  });
});
