import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/plugins", () => ({ pluginCall: vi.fn(), pluginSees: vi.fn() }));
vi.mock("../api/app", () => ({ copied: vi.fn() }));
vi.mock("../api/pluginKeeping", () => ({ pluginConfigure: vi.fn() }));

import { copied } from "../api/app";
import { pluginConfigure } from "../api/pluginKeeping";
import { pluginCall, pluginSees } from "../api/plugins";
import { BridgeRefusal, type Method } from "../plugins/bridge";
import { handOf, oneGesture } from "../plugins/gesture";
import {
  askedOf,
  COPY_METHOD,
  copies,
  copyAskedOf,
  type Found,
  LEAVE_METHOD,
  leaves,
  OPEN_METHOD,
  opens,
  setOpener,
  type Thing,
  wentBy,
  withinReach,
} from "../plugins/opening";

const call = vi.mocked(pluginCall);
const copy = vi.mocked(copied);
const configure = vi.mocked(pluginConfigure);
const opened = vi.fn();
// The window knows a doc by its id or by its file, and reads it in Rust by its id.
const FILES: Record<string, string> = { "dev_a-12": "d1" };
const opener = vi.fn((asked: Thing): Found | undefined => {
  if (asked.kind === "task")
    return {
      read: ["tasks.get", asked.id],
      open: () => opened(asked),
      address: () => Promise.resolve(`tisty://task?id=${asked.id}`),
    };
  if (asked.kind === "tag")
    return { read: ["links.getCard", `#${asked.id}`], open: () => opened(asked) };
  const id = FILES[asked.id] ?? asked.id;
  return id === "unknown"
    ? undefined
    : {
        read: ["docs.get", id],
        open: () => opened(asked),
        ...(id === "bare" ? {} : { address: () => Promise.resolve(`tisty://doc?file=${id}`) }),
      };
});

beforeEach(() => {
  call.mockReset().mockResolvedValue({});
  opened.mockReset();
  configure.mockReset().mockResolvedValue(undefined);
  copy.mockReset().mockResolvedValue(undefined);
  opener.mockClear();
  setOpener(opener);
});

afterEach(() => setOpener(null));

describe("askedOf", () => {
  it("accepts a task, a document, a tag or a file, each by its kind and its id", () => {
    for (const kind of ["task", "doc", "tag", "file"])
      expect(askedOf({ kind, id: "one" })).toEqual({ kind, id: "one" });
    const longest = { kind: "task", id: "a".repeat(200) };
    expect(askedOf(longest)).toEqual(longest);
  });

  it("takes inFolder for a file alone, and only as a yes or a no", () => {
    for (const inFolder of [true, false]) {
      const file = { kind: "file", id: "kept/a.png", inFolder };
      expect(askedOf(file)).toEqual(file);
    }
    expect(askedOf({ kind: "file", id: "kept/a.png", inFolder: "yes" })).toBeUndefined();
    expect(askedOf({ kind: "task", id: "t1", inFolder: true })).toBeUndefined();
    expect(askedOf({ kind: "doc", id: "d1", inFolder: false })).toBeUndefined();
  });

  it("refuses anything else", () => {
    for (const bad of [
      undefined,
      null,
      "t1",
      7,
      [],
      ["t1"],
      {},
      { id: "t1" },
      { kind: "task" },
      { kind: "task", id: "" },
      { kind: "task", id: 1 },
      { kind: "doc", id: null },
      { kind: "task", id: "a".repeat(201) },
      { kind: "folder", id: "f1" },
      { kind: "task", id: "t", extra: 1 },
      { task: "t1" },
      { doc: "d1" },
      { file: "kept/a.png", folder: true },
    ])
      expect(askedOf(bad), JSON.stringify(bad)).toBeUndefined();
  });
});

describe("ui.open with its own settings", () => {
  const run = (allowed: () => boolean, args: unknown) =>
    opens(
      "my-plugin",
      allowed,
      handOf(() => true),
    )[OPEN_METHOD].run(args);

  it("opens the window of the plugin that calls and answers null", async () => {
    await expect(run(() => true, { kind: "settings" })).resolves.toBeNull();
    expect(configure).toHaveBeenCalledExactlyOnceWith("my-plugin");
    expect(opener).not.toHaveBeenCalled();
    expect(call).not.toHaveBeenCalled();
  });

  it("takes no other plugin's name nor another kind", async () => {
    for (const bad of [
      { kind: "settings", plugin: "other" },
      { kind: "settings", id: "other" },
      { kind: "settings", id: "t1" },
      { kind: "settings", inFolder: true },
      { kind: "permissions" },
      { kind: null },
    ])
      await expect(run(() => true, bad)).rejects.toMatchObject({ code: "invalid" });
    expect(configure).not.toHaveBeenCalled();
  });

  it("opens nothing on its own, and answers the same", async () => {
    await expect(run(() => false, { kind: "settings" })).resolves.toBeNull();
    expect(configure).not.toHaveBeenCalled();
  });

  it("waits for the person to act where opening the rest does not", async () => {
    let acted = false;
    const open = opens(
      "my-plugin",
      () => true,
      handOf(() => acted),
    )[OPEN_METHOD];

    await expect(open.run({ kind: "settings" })).resolves.toBeNull();
    expect(configure).not.toHaveBeenCalled();
    await open.run({ kind: "task", id: "t1" });
    expect(opened).toHaveBeenCalledOnce();

    acted = true;
    await open.run({ kind: "settings" });
    expect(configure).toHaveBeenCalledExactlyOnceWith("my-plugin");
  });

  it("answers the same when the window would not open", async () => {
    configure.mockRejectedValue({ code: "gone" });
    await expect(run(() => true, { kind: "settings" })).resolves.toBeNull();
  });
});

describe("copyAskedOf", () => {
  it("accepts a task or a doc", () => {
    expect(copyAskedOf({ task: "t1" })).toEqual({ task: "t1" });
    expect(copyAskedOf({ doc: "d1" })).toEqual({ doc: "d1" });
  });

  it("refuses a tag, a file and what askedOf refuses", () => {
    expect(copyAskedOf({ tag: "work" })).toBeUndefined();
    expect(copyAskedOf({ file: "kept/a.png" })).toBeUndefined();
    expect(copyAskedOf({ task: "t", doc: "d" })).toBeUndefined();
    expect(copyAskedOf(null)).toBeUndefined();
  });
});

describe("copies", () => {
  const run = (allowed: () => boolean, args: unknown) =>
    copies(
      "my-plugin",
      allowed,
      handOf(() => true),
    )[COPY_METHOD].run(args);

  it("is guarded by a permission of its own", () => {
    expect(
      copies(
        "p",
        () => true,
        handOf(() => true),
      )[COPY_METHOD].permission,
    ).toBe("ui.copy");
  });

  it("refuses bad arguments as invalid", async () => {
    for (const bad of [{ tag: "work" }, { task: 1 }, {}, undefined]) {
      const refused = (await run(() => true, bad).catch((e) => e)) as BridgeRefusal;
      expect(refused).toBeInstanceOf(BridgeRefusal);
      expect(refused.code).toBe("invalid");
    }
    expect(copy).not.toHaveBeenCalled();
    expect(call).not.toHaveBeenCalled();
  });

  it("copies the address of a task the plugin can read and answers null", async () => {
    await expect(run(() => true, { task: "t1" })).resolves.toBeNull();
    expect(call).toHaveBeenCalledWith("my-plugin", "tasks.get", { id: "t1" });
    expect(copy).toHaveBeenCalledWith("tisty://task?id=t1");
  });

  it("copies no link without a press in its frame, and answers null all the same", async () => {
    const method = copies(
      "my-plugin",
      () => true,
      handOf(() => false),
    )[COPY_METHOD];

    await expect(method.run({ task: "t1" })).resolves.toBeNull();
    await expect(method.run({ doc: "d1" })).resolves.toBeNull();
    expect(opener).not.toHaveBeenCalled();
    expect(call).not.toHaveBeenCalled();
    expect(copy).not.toHaveBeenCalled();
  });

  it("copies the address of a doc", async () => {
    await expect(run(() => true, { doc: "d1" })).resolves.toBeNull();
    expect(copy).toHaveBeenCalledWith("tisty://doc?file=d1");
  });

  it("does not copy what cannot be read, and answers null", async () => {
    for (const message of ["denied", "missing"]) {
      call.mockRejectedValue({ code: 8, message });
      await expect(run(() => true, { task: "t1" })).resolves.toBeNull();
    }
    expect(copy).not.toHaveBeenCalled();
  });

  it.each([
    { message: "too-big", by: [], copies: 1 },
    { message: "behind", by: ["my-plugin"], copies: 1 },
    { message: "failed", by: ["my-plugin"], copies: 1 },
    { message: "failed", by: ["another"], copies: 0 },
    { message: "denied", by: ["my-plugin"], copies: 0 },
  ])(
    "copies the link of a doc with no words to hand over only when in reach: $message, $by",
    async ({ message, by, copies: times }) => {
      call.mockRejectedValue({ code: 8, message });
      vi.mocked(pluginSees).mockResolvedValue({
        locked: false,
        archived: false,
        by: Object.fromEntries(by.map((one) => [one, null])),
      });
      await expect(run(() => true, { doc: "d1" })).resolves.toBeNull();
      expect(copy).toHaveBeenCalledTimes(times);
    },
  );

  it("does not look anything up or read when not allowed", async () => {
    await expect(run(() => false, { task: "t1" })).resolves.toBeNull();
    expect(opener).not.toHaveBeenCalled();
    expect(call).not.toHaveBeenCalled();
    expect(copy).not.toHaveBeenCalled();
  });

  it("does not copy when it stops being allowed while reading", async () => {
    let on = true;
    call.mockImplementation(async () => {
      on = false;
      return {};
    });
    await expect(run(() => on, { task: "t1" })).resolves.toBeNull();
    expect(copy).not.toHaveBeenCalled();
  });

  it("does not copy, nor even read, when the found has no address", async () => {
    await expect(run(() => true, { doc: "bare" })).resolves.toBeNull();
    expect(call).not.toHaveBeenCalled();
    expect(copy).not.toHaveBeenCalled();
  });

  it("does not copy what the window does not know", async () => {
    await expect(run(() => true, { doc: "unknown" })).resolves.toBeNull();
    expect(copy).not.toHaveBeenCalled();
  });

  it("copes with no opener set", async () => {
    setOpener(null);
    await expect(run(() => true, { task: "t1" })).resolves.toBeNull();
    expect(copy).not.toHaveBeenCalled();
  });
});

describe("leaves", () => {
  it("is guarded by the ui.views permission", () => {
    expect(leaves(undefined, () => true)[LEAVE_METHOD].permission).toBe("ui.views");
  });

  it("leaves when allowed and answers null", async () => {
    const leave = vi.fn();
    await expect(leaves(leave, () => true)[LEAVE_METHOD].run(undefined)).resolves.toBeNull();
    expect(leave).toHaveBeenCalledTimes(1);
  });

  it("does not leave when not allowed", async () => {
    const leave = vi.fn();
    await expect(leaves(leave, () => false)[LEAVE_METHOD].run(undefined)).resolves.toBeNull();
    expect(leave).not.toHaveBeenCalled();
  });

  it("goes nowhere when given what it does not take", async () => {
    const leave = vi.fn();
    const { run } = leaves(leave, () => true)[LEAVE_METHOD];
    await expect(run({})).resolves.toBeNull();
    leave.mockClear();

    await expect(run({ to: "docs" })).rejects.toMatchObject({ code: "invalid" });
    expect(leave).not.toHaveBeenCalled();
  });

  it("answers null with nowhere to leave to", async () => {
    await expect(leaves(undefined, () => true)[LEAVE_METHOD].run(undefined)).resolves.toBeNull();
  });
});

describe("opens", () => {
  const run = (allowed: () => boolean, args: unknown) => {
    const method = opens(
      "my-plugin",
      allowed,
      handOf(() => false),
    )[OPEN_METHOD];
    return method.run(args);
  };

  it("is guarded by the ui.open permission", () => {
    expect(
      opens(
        "p",
        () => true,
        handOf(() => false),
      )[OPEN_METHOD].permission,
    ).toBe("ui.open");
  });

  it("refuses bad arguments as invalid", async () => {
    const refused = (await run(() => true, { kind: "task", id: 1 }).catch(
      (e) => e,
    )) as BridgeRefusal;
    expect(refused).toBeInstanceOf(BridgeRefusal);
    expect(refused.code).toBe("invalid");
    expect(opened).not.toHaveBeenCalled();
    expect(call).not.toHaveBeenCalled();
  });

  it("answers null and opens a task the plugin can read", async () => {
    await expect(run(() => true, { kind: "task", id: "t1" })).resolves.toBeNull();
    expect(call).toHaveBeenCalledWith("my-plugin", "tasks.get", { id: "t1" });
    expect(opened).toHaveBeenCalledWith({ kind: "task", id: "t1" });
  });

  it("opens a tag it can read through links.getCard", async () => {
    await expect(run(() => true, { kind: "tag", id: "work" })).resolves.toBeNull();
    expect(call).toHaveBeenCalledWith("my-plugin", "links.getCard", { id: "#work" });
    expect(opened).toHaveBeenCalledWith({ kind: "tag", id: "work" });
  });

  it("opens a doc through docs.get", async () => {
    await expect(run(() => true, { kind: "doc", id: "d1" })).resolves.toBeNull();
    expect(call).toHaveBeenCalledWith("my-plugin", "docs.get", { id: "d1" });
    expect(opened).toHaveBeenCalledWith({ kind: "doc", id: "d1" });
  });

  it("opens a file only right after a press, and spends it whether or not it can be read", async () => {
    const hand = oneGesture();
    const { [OPEN_METHOD]: open } = opens("my-plugin", () => true, hand);
    const file = { kind: "file", id: "files/ticket.pdf" };

    await expect(open.run(file)).resolves.toBeNull();
    await expect(open.run({ ...file, inFolder: true })).resolves.toBeNull();
    expect(opener).not.toHaveBeenCalled();
    expect(call).not.toHaveBeenCalled();

    hand.made();
    await open.run(file);
    expect(opened).toHaveBeenCalledExactlyOnceWith(file);
    await open.run(file);
    expect(opened).toHaveBeenCalledOnce();

    hand.made();
    call.mockRejectedValueOnce({ code: 8, message: "denied" });
    await expect(open.run(file)).resolves.toBeNull();
    await open.run(file);
    expect(opened).toHaveBeenCalledOnce();
  });

  it("answers null without opening when it cannot be read", async () => {
    call.mockRejectedValue(new Error("denied"));
    await expect(run(() => true, { kind: "task", id: "t1" })).resolves.toBeNull();
    expect(opened).not.toHaveBeenCalled();
  });

  it.each([
    { message: "missing", by: ["my-plugin"], opens: 1 },
    { message: "missing", by: ["another"], opens: 0 },
    { message: "too-big", by: [], opens: 1 },
    { message: "behind", by: ["my-plugin"], opens: 1 },
    { message: "behind", by: ["another"], opens: 0 },
    { message: "denied", by: ["my-plugin"], opens: 0 },
  ])(
    "lets the window tell the person of a doc with no words here only when in reach: $message, $by",
    async ({ message, by, opens: times }) => {
      call.mockRejectedValue({ code: 8, message });
      vi.mocked(pluginSees).mockResolvedValue({
        locked: false,
        archived: false,
        by: Object.fromEntries(by.map((one) => [one, null])),
      });
      await expect(run(() => true, { kind: "doc", id: "d1" })).resolves.toBeNull();
      expect(opened).toHaveBeenCalledTimes(times);
    },
  );

  it("never opens a task it is told is missing, even when its id is one of a document it reaches", async () => {
    call.mockRejectedValue({ code: 8, message: "missing" });
    vi.mocked(pluginSees).mockResolvedValue({
      locked: false,
      archived: false,
      by: { "my-plugin": null },
    });
    await expect(run(() => true, { kind: "task", id: "t1" })).resolves.toBeNull();
    expect(opened).not.toHaveBeenCalled();
  });

  it("does not even read when not allowed beforehand", async () => {
    await expect(run(() => false, { kind: "task", id: "t1" })).resolves.toBeNull();
    expect(call).not.toHaveBeenCalled();
    expect(opened).not.toHaveBeenCalled();
  });

  it("does not open when it stops being allowed while reading", async () => {
    let on = true;
    call.mockImplementation(async () => {
      on = false;
      return {};
    });
    await expect(run(() => on, { kind: "task", id: "t1" })).resolves.toBeNull();
    expect(call).toHaveBeenCalledTimes(1);
    expect(opened).not.toHaveBeenCalled();
  });

  it("answers the same for a missing and a present id", async () => {
    const present = await run(() => true, { kind: "doc", id: "here" });
    call.mockRejectedValue(new Error("not found"));
    const missing = await run(() => true, { kind: "doc", id: "gone" });
    expect(missing).toStrictEqual(present);
  });

  it("copes with no opener set", async () => {
    setOpener(null);
    await expect(run(() => true, { kind: "task", id: "t1" })).resolves.toBeNull();
    expect(call).not.toHaveBeenCalled();
  });

  it("opens a doc named by the file its links give, read in Rust by its id", async () => {
    await expect(run(() => true, { kind: "doc", id: "dev_a-12" })).resolves.toBeNull();
    expect(call).toHaveBeenCalledWith("my-plugin", "docs.get", { id: "d1" });
    expect(opened).toHaveBeenCalledWith({ kind: "doc", id: "dev_a-12" });
  });

  it("answers null without reading what the window does not know", async () => {
    await expect(run(() => true, { kind: "doc", id: "unknown" })).resolves.toBeNull();
    expect(call).not.toHaveBeenCalled();
    expect(opened).not.toHaveBeenCalled();
  });

  it("does not look anything up when not allowed", async () => {
    await run(() => false, { kind: "doc", id: "d1" });
    expect(opener).not.toHaveBeenCalled();
  });
});

describe("withinReach", () => {
  it("keeps a doc and a task the plugin may read", async () => {
    const asked = { command: "c", doc: "D", task: "T" };
    expect(await withinReach("kanban", asked)).toEqual(asked);
    expect(call).toHaveBeenCalledWith("kanban", "docs.get", { id: "D" });
    expect(call).toHaveBeenCalledWith("kanban", "tasks.get", { id: "T" });
  });

  it("leaves out the task when only the doc is readable, and the doc when only the task is", async () => {
    call.mockImplementation((_plugin, method) =>
      method === "docs.get" ? Promise.resolve({}) : Promise.reject(new BridgeRefusal("denied")),
    );
    expect(await withinReach("kanban", { command: "c", doc: "D", task: "T" })).toEqual({
      command: "c",
      doc: "D",
    });
    call.mockImplementation((_plugin, method) =>
      method === "tasks.get" ? Promise.resolve({}) : Promise.reject(new BridgeRefusal("denied")),
    );
    expect(await withinReach("kanban", { command: "c", doc: "D", task: "T" })).toEqual({
      command: "c",
      task: "T",
    });
  });

  it("gives the bare command when neither is readable or none was open", async () => {
    call.mockRejectedValue(new BridgeRefusal("denied"));
    expect(await withinReach("kanban", { command: "c", doc: "D", task: "T" })).toEqual({
      command: "c",
    });
    call.mockClear();
    expect(await withinReach("kanban", { command: "c" })).toEqual({ command: "c" });
    expect(call).not.toHaveBeenCalled();
  });

  it("hands over the option the person took as it is, with nothing to judge", async () => {
    const asked = { command: "c", choice: "claude" };
    expect(await withinReach("kanban", asked)).toEqual(asked);
    expect(call).not.toHaveBeenCalled();
  });

  it("keeps a folder and a list only when Rust says the plugin may read them, and its own entry", async () => {
    vi.mocked(pluginSees).mockImplementation((at) =>
      at === "folder"
        ? Promise.resolve({ locked: false, archived: false, by: { kanban: null } })
        : Promise.resolve({ locked: false, archived: false, by: { other: null } }),
    );
    const asked = { command: "c", folder: "F", list: "L", view: "board" };
    expect(await withinReach("kanban", asked)).toEqual({
      command: "c",
      folder: "F",
      view: "board",
    });
    vi.mocked(pluginSees).mockRejectedValue(new Error("gone"));
    expect(await withinReach("kanban", { command: "c", folder: "F" })).toEqual({ command: "c" });
    expect(call).not.toHaveBeenCalled();
  });

  it("asks again while the plugin is busy, and never says that nothing is open", async () => {
    vi.useFakeTimers();
    try {
      const busy = { code: 2, message: "busy" };
      call.mockRejectedValueOnce(busy).mockRejectedValueOnce(busy).mockResolvedValue({});
      const told = withinReach("kanban", { command: "c", doc: "D" });
      await vi.runAllTimersAsync();
      expect(await told).toEqual({ command: "c", doc: "D" });
      expect(call).toHaveBeenCalledTimes(3);

      call.mockReset().mockRejectedValue(busy);
      const never = withinReach("kanban", { command: "c", doc: "D" });
      const refused = expect(never).rejects.toMatchObject({ code: "busy" });
      await vi.runAllTimersAsync();
      await refused;
    } finally {
      vi.useRealTimers();
    }
  });
});

describe("what a move just made", () => {
  const moving = (said: Promise<unknown>) => {
    const methods: Record<string, Method> = {
      "docs.moveEntry": { permission: "docs.write", run: () => said },
    };
    const went = wentBy(methods);
    const move = (kind: string) =>
      Promise.resolve(methods["docs.moveEntry"].run({ kind }, new AbortController().signal));
    const { [OPEN_METHOD]: open } = opens(
      "ideas",
      () => true,
      handOf(() => true),
      went,
    );
    return { move, open: (at: object) => open.run(at, new AbortController().signal) };
  };
  beforeEach(() => {
    call.mockRejectedValue("denied");
  });

  it.each([
    ["task", { kind: "task", id: "made" }, { kind: "doc", id: "made" }],
    ["diary", { kind: "doc", id: "made" }, { kind: "task", id: "made" }],
    ["doc", { kind: "doc", id: "made" }, { kind: "task", id: "made" }],
  ])("opens for a page that cannot read it: %s", async (kind, at, other) => {
    const { move, open } = moving(Promise.resolve({ id: "made", removed: true, title: null }));
    await open(at);
    expect(opened).not.toHaveBeenCalled();

    expect(await move(kind)).toEqual({ id: "made", removed: true, title: null });
    await open(other);
    expect(opened).not.toHaveBeenCalled();
    await open(at);
    expect(opened).toHaveBeenCalledWith(at);
  });

  it("opens nothing when the move was refused", async () => {
    const { move, open } = moving(Promise.reject(new BridgeRefusal("busy")));
    await expect(move("task")).rejects.toThrow("busy");
    await open({ kind: "task", id: "made" });
    expect(opened).not.toHaveBeenCalled();
  });
});
