import { beforeEach, describe, expect, it, vi } from "vitest";
import { keptInTurn, PASTED_UP_TO, pastedKept } from "../kept";
import { saidPlainly } from "../refusal";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; name: string }[],
  answer: (_name: string): Promise<string> => Promise.resolve(""),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, _bytes: Uint8Array, options?: { headers: Record<string, string> }) => {
    if (cmd !== "attach_pasted" || !options) return Promise.resolve();
    const name = decodeURIComponent(options.headers["x-name"]);
    ipc.calls.push({ cmd, name });
    return ipc.answer(name);
  },
}));

const fileNamed = (name: string, size = 3) => {
  const one = new File([new Uint8Array(size)], name, { type: "image/png" });
  const read = vi.fn(() => Promise.resolve(new ArrayBuffer(size)));
  Object.defineProperty(one, "arrayBuffer", { value: read });
  return { one, read };
};

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

beforeEach(() => {
  ipc.calls.length = 0;
  ipc.answer = (name) => Promise.resolve(`![${name}](${name})`);
});

describe("pasted files kept one at a time", () => {
  it("does not read the second file until the first one is attached", async () => {
    const first = fileNamed("a.png");
    const second = fileNamed("b.png");
    let release: (markdown: string) => void = () => undefined;
    ipc.answer = (name) =>
      name === "a.png"
        ? new Promise<string>((resolve) => {
            release = resolve;
          })
        : Promise.resolve(`![${name}](${name})`);

    const kept = pastedKept([first.one, second.one], () => undefined);
    await settle();
    expect(first.read).toHaveBeenCalledTimes(1);
    expect(ipc.calls.map((one) => one.name)).toEqual(["a.png"]);
    expect(second.read).not.toHaveBeenCalled();

    release("![a.png](a.png)");
    expect(await kept).toBe("![a.png](a.png)\n\n![b.png](b.png)");
    expect(second.read).toHaveBeenCalledTimes(1);
    expect(ipc.calls.map((one) => one.name)).toEqual(["a.png", "b.png"]);
  });

  it("starts each try only after the previous one settled, even after a failure", async () => {
    const log: string[] = [];
    const later = (label: string, outcome: "ok" | "fail") => () => {
      log.push(`start ${label}`);
      return new Promise<string>((resolve, reject) => {
        setTimeout(() => {
          log.push(`end ${label}`);
          if (outcome === "ok") resolve(label);
          else reject(new Error(label));
        }, 5);
      });
    };

    const kept = await keptInTurn(
      [later("a", "fail"), later("b", "ok"), later("c", "ok")],
      () => undefined,
    );

    expect(kept).toBe("b\n\nc");
    expect(log).toEqual(["start a", "end a", "start b", "end b", "start c", "end c"]);
  });

  it("keeps the others when one in the middle fails and tells only the first failure", async () => {
    const problem = { code: "cannotRead", name: "b.png" };
    ipc.answer = (name) =>
      name === "b.png" ? Promise.reject(problem) : Promise.resolve(`![${name}](${name})`);
    const told: string[] = [];

    const kept = await pastedKept(
      [fileNamed("a.png").one, fileNamed("b.png").one, fileNamed("c.png").one],
      (said) => told.push(said),
    );

    expect(kept).toBe("![a.png](a.png)\n\n![c.png](c.png)");
    expect(told).toEqual([saidPlainly(problem)]);
    expect(ipc.calls.map((one) => one.name)).toEqual(["a.png", "b.png", "c.png"]);
  });

  it("keeps the others when reading a file fails", async () => {
    const broken = fileNamed("b.png");
    const problem = new Error("unreadable");
    broken.read.mockImplementation(() => Promise.reject(problem));
    const told: string[] = [];

    const kept = await pastedKept(
      [fileNamed("a.png").one, broken.one, fileNamed("c.png").one],
      (said) => told.push(said),
    );

    expect(kept).toBe("![a.png](a.png)\n\n![c.png](c.png)");
    expect(told).toEqual([saidPlainly(problem)]);
    expect(ipc.calls.map((one) => one.name)).toEqual(["a.png", "c.png"]);
  });

  it("refuses a file that is too big without reading it and keeps the others", async () => {
    const big = fileNamed("big.png");
    Object.defineProperty(big.one, "size", { value: PASTED_UP_TO + 1 });
    const told: string[] = [];

    const kept = await pastedKept(
      [fileNamed("a.png").one, big.one, fileNamed("c.png").one],
      (said) => told.push(said),
    );

    expect(big.read).not.toHaveBeenCalled();
    expect(kept).toBe("![a.png](a.png)\n\n![c.png](c.png)");
    expect(told).toEqual([saidPlainly({ code: "attachmentTooBig", name: "650 MB" })]);
    expect(ipc.calls.map((one) => one.name)).toEqual(["a.png", "c.png"]);
  });

  it("keeps the order of the files and joins them with a blank line", async () => {
    const told: string[] = [];
    const kept = await pastedKept(
      ["z.png", "a.png", "m.png"].map((name) => fileNamed(name).one),
      (said) => told.push(said),
    );
    expect(kept).toBe("![z.png](z.png)\n\n![a.png](a.png)\n\n![m.png](m.png)");
    expect(told).toEqual([]);
  });

  it("gives nothing for an empty list and for files that all failed", async () => {
    const told: string[] = [];
    expect(await pastedKept([], (said) => told.push(said))).toBe("");
    expect(told).toEqual([]);

    ipc.answer = () => Promise.reject({ code: "cannotRead", name: "x" });
    expect(
      await pastedKept([fileNamed("a.png").one, fileNamed("b.png").one], (said) => told.push(said)),
    ).toBe("");
    expect(told).toHaveLength(1);
  });
});
