import { beforeEach, describe, expect, it, vi } from "vitest";
import { keptInTurn, PASTED_PART, PASTED_UP_TO, pastedKept } from "../kept";
import { saidPlainly } from "../refusal";

type Sent = { name: string; headers: Record<string, string>; bytes: Uint8Array };

const ipc = vi.hoisted(() => ({
  calls: [] as Sent[],
  aborts: [] as Record<string, string>[],
  answer: (_name: string): Promise<string> => Promise.resolve(""),
  onPart: (_sent: Sent): Promise<string> | undefined => undefined,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, bytes: Uint8Array, options?: { headers: Record<string, string> }) => {
    if (cmd !== "attach_pasted_part" || !options) return Promise.resolve();
    if (options.headers["x-abort"] === "1") {
      ipc.aborts.push(options.headers);
      return Promise.resolve("");
    }
    const name = decodeURIComponent(options.headers["x-name"]);
    const sent = { name, headers: options.headers, bytes };
    ipc.calls.push(sent);
    const own = ipc.onPart(sent);
    if (own) return own;
    return options.headers["x-last"] === "1" ? ipc.answer(name) : Promise.resolve("");
  },
}));

const fileNamed = (name: string, size = 3) => {
  const one = new File([], name, { type: "image/png" });
  Object.defineProperty(one, "size", { value: size, configurable: true });
  const read = vi.fn(() => Promise.resolve(new ArrayBuffer(size)));
  const slice = vi.fn((from = 0, to = size) => ({
    arrayBuffer: () =>
      read().then(() => {
        const range = new DataView(new ArrayBuffer(8));
        range.setUint32(0, from);
        range.setUint32(4, Math.min(to, size));
        return range.buffer;
      }),
  }));
  Object.defineProperty(one, "slice", { value: slice });
  return { one, read, slice };
};

const rangeOf = (bytes: Uint8Array) => {
  const range = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  return [range.getUint32(0), range.getUint32(4)];
};

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

beforeEach(() => {
  ipc.calls.length = 0;
  ipc.aborts.length = 0;
  ipc.onPart = () => undefined;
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

    expect(big.slice).not.toHaveBeenCalled();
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

  it("sends a file in parts of PASTED_PART with the same upload and the last flag only on the final one", async () => {
    const big = fileNamed("big.png", 2 * PASTED_PART + 1024 * 1024);
    const told: string[] = [];

    const kept = await pastedKept([big.one], (said) => told.push(said));

    expect(kept).toBe("![big.png](big.png)");
    expect(told).toEqual([]);
    expect(ipc.calls.map((one) => one.headers["x-at"])).toEqual([
      "0",
      String(PASTED_PART),
      String(2 * PASTED_PART),
    ]);
    expect(ipc.calls.map((one) => one.headers["x-last"])).toEqual(["", "", "1"]);
    expect(new Set(ipc.calls.map((one) => one.headers["x-upload"])).size).toBe(1);
    expect(ipc.calls[0].headers["x-upload"]).toMatch(/^[0-9a-f]{32}$/);
    expect(ipc.calls.map((one) => rangeOf(one.bytes))).toEqual([
      [0, PASTED_PART],
      [PASTED_PART, 2 * PASTED_PART],
      [2 * PASTED_PART, 2 * PASTED_PART + 1024 * 1024],
    ]);
    expect(ipc.aborts).toEqual([]);
  });

  it("sends an empty file as one last part at 0", async () => {
    const empty = fileNamed("empty.png", 0);

    const kept = await pastedKept([empty.one], () => undefined);

    expect(kept).toBe("![empty.png](empty.png)");
    expect(ipc.calls).toHaveLength(1);
    expect(ipc.calls[0].headers["x-at"]).toBe("0");
    expect(ipc.calls[0].headers["x-last"]).toBe("1");
    expect(rangeOf(ipc.calls[0].bytes)).toEqual([0, 0]);
  });

  it("aborts the upload and tells the error when a middle part fails", async () => {
    const big = fileNamed("big.png", 3 * PASTED_PART);
    const problem = { code: "cannotRead", name: "big.png" };
    ipc.onPart = (sent) =>
      sent.headers["x-at"] === String(PASTED_PART) ? Promise.reject(problem) : undefined;
    const told: string[] = [];

    const kept = await pastedKept([big.one], (said) => told.push(said));

    expect(kept).toBe("");
    expect(told).toEqual([saidPlainly(problem)]);
    expect(ipc.calls).toHaveLength(2);
    expect(ipc.aborts).toHaveLength(1);
    expect(ipc.aborts[0]["x-upload"]).toBe(ipc.calls[0].headers["x-upload"]);
    expect(ipc.aborts[0]["x-abort"]).toBe("1");
  });

  it("never reads nor sends a file over PASTED_UP_TO", async () => {
    const huge = fileNamed("huge.png");
    Object.defineProperty(huge.one, "size", { value: PASTED_UP_TO + 1 });
    const told: string[] = [];

    await pastedKept([huge.one], (said) => told.push(said));

    expect(huge.slice).not.toHaveBeenCalled();
    expect(ipc.calls).toEqual([]);
    expect(ipc.aborts).toEqual([]);
    expect(told).toHaveLength(1);
  });
});
