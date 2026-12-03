import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { askWith, closed, docBackToLibrary, docWithTaskAgreed, stayingFor } from "../closing";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: unknown }[],
  leaving: undefined as unknown,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: unknown) => {
    ipc.calls.push({ cmd, args });
    return Promise.resolve(cmd === "docs_leaving" ? ipc.leaving : { id: "t1" });
  },
}));

const names = () => ipc.calls.map((one) => one.cmd);

beforeEach(() => {
  ipc.calls.length = 0;
  ipc.leaving = [];
});

afterEach(() => askWith(null));

describe("asking what stays in the library on closing", () => {
  it("asks nothing and keeps nothing back when no document goes with the task", async () => {
    const asker = vi.fn();
    askWith(asker);

    expect(await stayingFor("t1", false)).toEqual([]);
    expect(asker).not.toHaveBeenCalled();
  });

  it("takes a window that does not answer as nothing leaving", async () => {
    ipc.leaving = undefined;
    expect(await stayingFor("t1", true)).toEqual([]);
  });

  it("asks once for a whole batch and hands each task only its own files", async () => {
    ipc.leaving = [
      { task: "a", file: "d-1", title: "One" },
      { task: "b", file: "d-2", title: "Two" },
    ];
    const asker = vi.fn(async () => ["d-1", "d-2"]);
    askWith(asker);

    const [a, b, c] = await Promise.all([
      stayingFor("a", false),
      stayingFor("b", false),
      stayingFor("c", false),
    ]);

    expect(names()).toEqual(["docs_leaving"]);
    expect(ipc.calls[0].args).toEqual({ ids: ["a", "b", "c"], drop: false });
    expect(asker).toHaveBeenCalledOnce();
    expect(a).toEqual(["d-1"]);
    expect(b).toEqual(["d-2"]);
    expect(c).toEqual([]);
  });

  it("keeps everything in the library when there is no one to ask", async () => {
    ipc.leaving = [{ task: "a", file: "d-1", title: "One" }];
    askWith(null);
    expect(await stayingFor("a", false)).toEqual(["d-1"]);
  });

  it("puts a second question after the first instead of over it", async () => {
    ipc.leaving = [{ task: "a", file: "d-1", title: "One" }];
    const open: string[] = [];
    let release = () => {};
    askWith(async () => {
      open.push("in");
      await new Promise<void>((done) => {
        release = done;
      });
      open.push("out");
      return [];
    });

    const first = stayingFor("a", false);
    await vi.waitFor(() => expect(open).toEqual(["in"]));
    const second = stayingFor("a", true);
    await new Promise((done) => setTimeout(done, 10));
    expect(open).toEqual(["in"]);
    release();
    await first;
    await vi.waitFor(() => expect(open).toEqual(["in", "out", "in"]));
    release();
    await second;
  });

  it("asks closings and discards apart", async () => {
    await Promise.all([stayingFor("a", false), stayingFor("b", true)]);
    expect(ipc.calls.map((one) => (one.args as { drop: boolean }).drop).sort()).toEqual([
      false,
      true,
    ]);
  });
});

describe("closing a task once the person has answered", () => {
  it("closes with the files the person kept in the library", async () => {
    ipc.leaving = [{ task: "t1", file: "d-1", title: "One" }];
    askWith(async () => ["d-1"]);
    const closing = vi.fn(async () => ({ id: "t1" }) as never);

    await closed("t1", false, closing);

    expect(closing).toHaveBeenCalledWith(["d-1"]);
  });

  it("closes with nothing kept back when the answer is yes", async () => {
    ipc.leaving = [{ task: "t1", file: "d-1", title: "One" }];
    askWith(async () => []);
    const closing = vi.fn(async () => ({ id: "t1" }) as never);

    await closed("t1", false, closing);

    expect(closing).toHaveBeenCalledWith([]);
  });

  it("does not close when the person cancels, and gives the task back as it was", async () => {
    ipc.leaving = [{ task: "t1", file: "d-1", title: "One" }];
    askWith(async () => null);
    const closing = vi.fn();

    const task = await closed("t1", false, closing);

    expect(closing).not.toHaveBeenCalled();
    expect(names()).toEqual(["docs_leaving", "task_of"]);
    expect(task).toEqual({ id: "t1" });
  });

  it("fails every closing of a batch when the question cannot be put", async () => {
    ipc.leaving = [{ task: "a", file: "d-1", title: "One" }];
    askWith(async () => {
      throw new Error("no window");
    });

    const both = await Promise.allSettled([stayingFor("a", false), stayingFor("b", false)]);
    expect(both.map((one) => one.status)).toEqual(["rejected", "rejected"]);
  });
});

describe("bringing a document back by hand", () => {
  it("sends the file to the answers that take the line out or confirm it", async () => {
    await docBackToLibrary("d-1");
    await docWithTaskAgreed("d-2");
    expect(ipc.calls).toEqual([
      { cmd: "doc_back_to_library", args: { doc: "d-1" } },
      { cmd: "doc_with_task_agreed", args: { doc: "d-2" } },
    ]);
  });
});
