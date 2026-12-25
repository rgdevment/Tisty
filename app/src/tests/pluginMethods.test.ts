import { readFileSync } from "node:fs";
import { renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/documents", () => ({
  docAddress: vi.fn(async (id: string) => `tisty://doc?file=${id}`),
}));
vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  callToken: (() => {
    let made = 0;
    return () => `token-${++made}`;
  })(),
}));

import { docAddress } from "../api/documents";
import { pluginCall, pluginCancel } from "../api/plugins";
import { t } from "../locales";
import { NUMBERS } from "../plugins/api";
import { BridgeRefusal, granted, openBridge, type Refusal } from "../plugins/bridge";
import { setGroups } from "../plugins/linksSeen";
import { DRAFTS, KEEPS, READS, reads, SENDS, SHOWS, WRITES } from "../plugins/methods";
import { drawnHere } from "../plugins/pictured";
import { dismissed, useWrote, type Wrote } from "../plugins/wrote";
import { above } from "./above";

const call = vi.mocked(pluginCall);
const cancel = vi.mocked(pluginCancel);

const refusedByRust = (word: Refusal) => ({ code: NUMBERS[word], message: word });

function noticed(): readonly Wrote[] {
  const shown = renderHook(() => useWrote());
  const now = shown.result.current;
  shown.unmount();
  return now;
}

beforeEach(() => {
  for (const one of noticed()) dismissed(one.plugin);
  call.mockReset();
  cancel.mockClear();
});

describe("reads", () => {
  it("makes a method of each read and each store call with its permission", () => {
    const methods = reads("kanban-board");
    const all = { ...READS, ...KEEPS, ...SENDS, ...WRITES, ...DRAFTS, ...SHOWS };
    expect(Object.keys(methods).sort()).toEqual(Object.keys(all).sort());
    for (const [name, permission] of Object.entries(all)) {
      expect(methods[name].permission).toBe(permission);
    }
  });

  it("asks for store.own on every store call", () => {
    const methods = reads("kanban-board");
    for (const name of ["store.get", "store.set", "store.delete", "store.list"]) {
      expect(methods[name].permission).toBe("store.own");
    }
  });

  it("opens ui.setItems with the bars or, without them, with the views", () => {
    const { permission, beside } = reads("kanban-board")["ui.setItems"];
    expect([permission, beside]).toEqual(["ui.bars", "ui.views"]);
  });

  it("asks tasks.read to search tasks and docs.read to search documents", () => {
    const methods = reads("kanban-board");
    expect(methods["tasks.search"].permission).toBe("tasks.read");
    expect(methods["docs.search"].permission).toBe("docs.read");
  });

  it("asks tasks.read for tasks.listLists and docs.read for docs.listFolders", () => {
    const methods = reads("kanban-board");
    expect(methods["tasks.listLists"].permission).toBe("tasks.read");
    expect(methods["docs.listFolders"].permission).toBe("docs.read");
  });

  it("asks tasks.journal for the records and the notes of a task", () => {
    const methods = reads("kanban-board");
    for (const name of ["tasks.listRecords", "tasks.listNotes"] as const) {
      expect(READS[name]).toBe("tasks.journal");
      expect(methods[name].permission).toBe("tasks.journal");
    }
  });

  it("asks agents.sessions for who worked on a task", () => {
    expect(READS["agents.listSessions"]).toBe("agents.sessions");
    expect(reads("kanban-board")["agents.listSessions"].permission).toBe("agents.sessions");
  });

  it("asks platform.wsl for the list of WSL distros", () => {
    expect(READS["platform.listWsl"]).toBe("platform.wsl");
    expect(reads("kanban-board")["platform.listWsl"].permission).toBe("platform.wsl");
  });

  it("asks linked.read for the list and the get of the files outside Tisty", () => {
    expect(READS["linked.list"]).toBe("linked.read");
    expect(READS["linked.get"]).toBe("linked.read");
    const methods = reads("kanban-board");
    expect(methods["linked.list"].permission).toBe("linked.read");
    expect(methods["linked.get"].permission).toBe("linked.read");
  });

  it.each(["linked.read", "linked.status"])("no longer has a method named %s", (name) => {
    expect(Object.keys(reads("kanban-board"))).not.toContain(name);
  });

  it("leaves linked.check to the frames that ask for files, not to the plain reads", () => {
    expect(Object.keys(reads("kanban-board"))).not.toContain("linked.check");
  });

  it.each(["check", "list", "getWaiting", "getReaders", "planSkill", "getMeters", "get"])(
    "asks agents.read for agents.%s",
    (name) => {
      expect(READS[`agents.${name}` as keyof typeof READS]).toBe("agents.read");
      expect(reads("kanban-board")[`agents.${name}`].permission).toBe("agents.read");
    },
  );

  it.each(["getDiff", "getCopy"])(
    "asks agents.resolve for agents.%s, which reads a file outside Tisty",
    (name) => {
      expect(READS[`agents.${name}` as keyof typeof READS]).toBe("agents.resolve");
      expect(reads("kanban-board")[`agents.${name}`].permission).toBe("agents.resolve");
    },
  );

  it("leaves agents.keep to the asking of the person, never to a plain read", () => {
    expect(Object.keys(READS)).not.toContain("agents.keep");
    expect(Object.keys(reads("kanban-board"))).not.toContain("agents.keep");
  });

  it.each(["agents.doc", "agents.diff", "agents.copy"])("has no method named %s", (name) => {
    expect(Object.keys(READS)).not.toContain(name);
    expect(Object.keys(reads("kanban-board"))).not.toContain(name);
  });

  it.each([
    ["agents.get", { id: "doc-1" }, { places: [] }],
    ["agents.listHooks", { kind: "tisty" }, { items: [], next: null }],
    ["agents.getHook", { id: "doc-1" }, null],
    ["agents.getDiff", { id: "doc-1", at: "~/.claude/CLAUDE.md" }, { items: [], more: false }],
    [
      "agents.getCopy",
      { id: "doc-1", at: "~/.claude/CLAUDE.md", copy: 1 },
      { body: { text: "kept", cut: false } },
    ],
  ])("forwards %s with its args and returns the answer", async (name, args, said) => {
    call.mockResolvedValue(said);
    await expect(reads("kanban-board")[name].run(args)).resolves.toEqual(said);
    expect(call).toHaveBeenCalledWith("kanban-board", name, args, expect.any(String));
  });

  it("forwards an agents call with its args and returns the answer", async () => {
    const said = {
      items: [{ folder: "~/.claude/skills", readers: [], change: "add" }],
      next: null,
    };
    call.mockResolvedValue(said);
    const args = { name: "pdf", to: "global" };
    await expect(reads("kanban-board")["agents.planSkill"].run(args)).resolves.toEqual(said);
    expect(call).toHaveBeenCalledWith("kanban-board", "agents.planSkill", args, expect.any(String));
  });

  it.each<Refusal>(["unapproved", "missing", "too-big"])(
    "turns a linked %s rejection into its refusal, never a failure",
    async (code) => {
      call.mockRejectedValue(refusedByRust(code));
      const error = await reads("p")
        ["linked.get"].run({ path: "x" })
        .catch((e: unknown) => e);
      expect(error).toBeInstanceOf(BridgeRefusal);
      expect((error as BridgeRefusal).code).toBe(code);
    },
  );

  it("forwards the plugin, the name and the args, and returns the answer", async () => {
    call.mockResolvedValue([{ id: "1" }]);
    const methods = reads("kanban-board");
    const args = { list: "L1" };
    await expect(methods["tasks.list"].run(args)).resolves.toEqual([{ id: "1" }]);
    expect(call).toHaveBeenCalledWith("kanban-board", "tasks.list", args, expect.any(String));
  });

  it.each<Refusal>(["unknown", "denied", "invalid", "busy", "full", "agents-off"])(
    "turns a %s rejection into its refusal",
    async (code) => {
      call.mockRejectedValue(refusedByRust(code));
      const error = await reads("p")
        ["docs.get"].run({ id: "x" })
        .catch((e: unknown) => e);
      expect(error).toBeInstanceOf(BridgeRefusal);
      expect((error as BridgeRefusal).code).toBe(code);
    },
  );

  it("forwards a store.set call with its key and value untouched", async () => {
    call.mockResolvedValue(null);
    const args = { key: "board", value: { cols: [1, "two", null], nested: { a: true } } };
    await expect(reads("kanban-board")["store.set"].run(args)).resolves.toBeNull();
    expect(call).toHaveBeenCalledWith("kanban-board", "store.set", args, expect.any(String));
    expect(call.mock.calls[0]?.[2]).toBe(args);
  });

  it("passes a store.get value through, and a store.list list", async () => {
    call.mockResolvedValueOnce({ cols: 3 }).mockResolvedValueOnce(["board"]);
    const methods = reads("kanban-board");
    await expect(methods["store.get"].run({ key: "board" })).resolves.toEqual({ cols: 3 });
    await expect(methods["store.list"].run({})).resolves.toEqual(["board"]);
  });

  it("tells a full store apart from a failure of the plugin", async () => {
    call.mockRejectedValue(refusedByRust("full"));
    const error = await reads("p")
      ["store.set"].run({ key: "k", value: 1 })
      .catch((e: unknown) => e);
    expect((error as BridgeRefusal).code).toBe("full");
  });

  it("turns a call Rust stopped into a timeout, never a failure", async () => {
    call.mockRejectedValue(refusedByRust("timeout"));
    const error = await reads("p")
      ["docs.list"].run({})
      .catch((e: unknown) => e);
    expect((error as BridgeRefusal).code).toBe("timeout");
  });

  it("gives each call its own token", async () => {
    call.mockResolvedValue([]);
    const methods = reads("p");
    await methods["docs.list"].run({});
    await methods["docs.list"].run({});
    const tokens = call.mock.calls.map((one) => one[3]);
    expect(new Set(tokens).size).toBe(2);
  });

  it("stops the call in Rust, by its own token, once its signal aborts", async () => {
    let answer: (value: unknown) => void = () => {};
    call.mockImplementation(() => new Promise((done) => (answer = done)));
    const halt = new AbortController();
    const running = reads("kanban-board")["docs.list"].run({}, halt.signal);
    halt.abort();
    answer([]);
    await running;
    const token = call.mock.calls[0]?.[3];
    expect(cancel).toHaveBeenCalledTimes(1);
    expect(cancel).toHaveBeenCalledWith("kanban-board", token);
  });

  it("does not stop a call that ended before its signal aborts", async () => {
    call.mockResolvedValue([]);
    const halt = new AbortController();
    await reads("p")["docs.list"].run({}, halt.signal);
    halt.abort();
    expect(cancel).not.toHaveBeenCalled();
  });

  it("hands the plugin the data Rust sends with a refusal", async () => {
    call.mockRejectedValue({ code: -32602, message: "invalid", data: { field: "id" } });
    const channel = new MessageChannel();
    const seen: unknown[] = [];
    channel.port2.onmessage = (event) => seen.push(JSON.parse(event.data));
    const grant = [{ permission: "tasks.read" }];
    const bridge = openBridge(channel.port1, {
      methods: reads("p"),
      grants: granted(grant, grant),
    });
    channel.port2.postMessage(
      JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tasks.get", params: { id: "x" } }),
    );
    await vi.waitFor(() => expect(seen).toHaveLength(1));
    expect(seen[0]).toEqual({
      jsonrpc: "2.0",
      id: 1,
      error: {
        code: -32602,
        message: "invalid",
        data: { field: "id", said: t("pluginSaidInvalid") },
      },
    });
    bridge.stop();
    channel.port1.close();
    channel.port2.close();
  });

  it.each([["boom"], [new Error("denied")], [null], [42]])(
    "turns anything else (%s) into a failure",
    async (rejected) => {
      call.mockRejectedValue(rejected);
      const error = await reads("p")
        ["tasks.get"].run({ id: "x" })
        .catch((e: unknown) => e);
      expect(error).toBeInstanceOf(BridgeRefusal);
      expect((error as BridgeRefusal).code).toBe("failed");
    },
  );

  it("asks for tasks.write on every task write", () => {
    const methods = reads("kanban-board");
    for (const name of ["tasks.create", "tasks.addNote"]) {
      expect(methods[name].permission).toBe("tasks.write");
    }
  });

  it.each([
    ["tasks.create", { title: "x" }],
    ["tasks.addNote", { task: "T1", text: "x" }],
  ])(
    "leaves telling the person of %s to Rust, which knows if anything was written",
    async (name, args) => {
      call.mockResolvedValue({ id: "T1" });
      await expect(reads("kanban-board")[name].run(args)).resolves.toEqual({ id: "T1" });
      expect(noticed()).toEqual([]);
    },
  );

  it("tells nothing of a read, nor of a write that was refused", async () => {
    call.mockResolvedValueOnce([{ id: "T1" }]);
    await reads("kanban-board")["tasks.list"].run({});
    call.mockRejectedValueOnce(refusedByRust("denied"));
    await reads("kanban-board")
      ["tasks.addNote"].run({ task: "T1", text: "x" })
      .catch(() => undefined);
    expect(noticed()).toEqual([]);
  });

  it("passes closed through as Tisty's own word, never as a failure of the plugin", async () => {
    call.mockRejectedValue(refusedByRust("agents-off"));
    const error = await reads("p")
      ["tasks.addNote"].run({ task: "x", text: "y" })
      .catch((e: unknown) => e);
    expect(error).toBeInstanceOf(BridgeRefusal);
    expect((error as BridgeRefusal).code).toBe("agents-off");
    expect((error as BridgeRefusal).code).not.toBe("failed");
  });

  it("gives room past a plugin's own cap only to the network and the pictures", () => {
    const roomy = Object.entries(reads("p")).filter(([, one]) => one.longestAnswer !== undefined);
    expect(roomy.map(([name]) => name)).toEqual(["links.getNetwork", "links.getPreview"]);
    const whole = {
      nodes: Array.from({ length: 12_000 }, (_, n) => ({
        id: "01MA3F818YAEZ1G0TK7S7D4CRV",
        kind: "task",
        title: `${"a title as long as they come ".repeat(6)}${n}`,
        group: "01MA3F818YAEZ1G0TK7S7D4CRV",
        state: "open",
        when: "2026-12-21",
      })),
      edges: Array.from({ length: 40_000 }, () => [11_999, 11_998, 4]),
    };
    const size = JSON.stringify(whole).length;
    for (const [, one] of roomy) expect(one.longestAnswer).toBeGreaterThan(size);
  });

  it("asks for docs.write on every write of a document", () => {
    const methods = reads("notebook");
    for (const name of [
      "docs.update",
      "docs.append",
      "docs.addEntry",
      "docs.create",
      "docs.unflag",
    ]) {
      expect(methods[name].permission).toBe("docs.write");
    }
  });

  it("offers no method under the name of the docs.write permission", () => {
    expect(reads("notebook")["docs.write"]).toBeUndefined();
  });

  it("leaves telling the person of a document to Rust, so the window shows nothing itself", async () => {
    call.mockResolvedValue({ id: "D1", print: "p1" });
    await expect(
      reads("notebook")["docs.update"].run({ id: "D1", print: "p0", text: "x" }),
    ).resolves.toEqual({ id: "D1", print: "p1" });
    expect(call).toHaveBeenCalledWith(
      "notebook",
      "docs.update",
      { id: "D1", print: "p0", text: "x" },
      expect.any(String),
    );
    expect(noticed()).toEqual([]);
  });

  it.each<Refusal>(["locked", "behind", "unfit", "changed"])(
    "passes %s through as Tisty's own word, never as a failure of the plugin",
    async (code) => {
      call.mockRejectedValue(refusedByRust(code));
      const error = await reads("p")
        ["docs.addEntry"].run({ type: "diary", text: "x" })
        .catch((e: unknown) => e);
      expect(error).toBeInstanceOf(BridgeRefusal);
      expect((error as BridgeRefusal).code).toBe(code);
    },
  );

  it("carries the groups its nodes stand in on a links.getNetwork answer", async () => {
    setGroups(() => [
      { id: "f1", name: "Work", color: "blue", agents: false },
      { id: "f2", name: "Home", color: null, agents: false },
    ]);
    call.mockResolvedValueOnce({ nodes: [{ id: "n", group: "f1" }], edges: [] });
    const said = await reads("p")["links.getNetwork"].run({});
    setGroups(null);
    expect(said).toEqual({
      nodes: [{ id: "n", group: "f1" }],
      edges: [],
      groups: [{ id: "f1", name: "Work", color: "blue", agents: false }],
    });
  });

  it("gives a plugin the card the contract shows, with the address Rust leaves for the window to write", async () => {
    const contract = JSON.parse(
      readFileSync(above("packages/tisty-api/contract/openrpc.json"), "utf8"),
    ) as { methods: { name: string; examples: { result: { value: { address: string } } }[] }[] };
    const shown = contract.methods.find((one) => one.name === "links.getCard")?.examples[0]?.result
      .value;
    expect(shown?.address).toMatch(/^tisty:\/\/doc\//);
    vi.mocked(docAddress).mockResolvedValueOnce(shown?.address ?? "");
    call.mockResolvedValueOnce({ ...shown, address: null });
    expect(await reads("p")["links.getCard"].run({ id: "d1" })).toEqual(shown);

    vi.mocked(docAddress).mockRejectedValueOnce("noSuchDoc");
    call.mockResolvedValueOnce({ ...shown, address: null });
    expect(await reads("p")["links.getCard"].run({ id: "d1" })).toEqual({
      ...shown,
      address: null,
    });
  });

  it("carries the address on a links.getCard answer", async () => {
    call.mockResolvedValueOnce({ kind: "task", id: "T1" });
    expect(await reads("p")["links.getCard"].run({ id: "T1" })).toEqual({
      kind: "task",
      id: "T1",
      address: "tisty://task?id=T1",
    });
    call.mockResolvedValueOnce({ kind: "doc", id: "d1" });
    expect(await reads("p")["links.getCard"].run({ id: "d1" })).toEqual({
      kind: "doc",
      id: "d1",
      address: "tisty://doc?file=d1",
    });
  });

  it("leaves the answer of any other read as it came", async () => {
    const listed = [{ id: "T1", nodes: [] }];
    call.mockResolvedValueOnce(listed);
    expect(await reads("p")["tasks.list"].run({})).toBe(listed);
  });
});

describe("a picture Rust cannot draw", () => {
  const svg = "data:image/svg+xml;base64,PHN2Zy8+";
  const avif = "data:image/avif;base64,AAAA";
  const png = "data:image/png;base64,AA==";
  let size: [number, number];
  let decode: () => Promise<void>;
  let canvas: HTMLCanvasElement | undefined;
  let brush: { drawImage: ReturnType<typeof vi.fn> } | null;
  let made: string;

  beforeEach(() => {
    size = [200, 100];
    decode = async () => undefined;
    canvas = undefined;
    brush = { drawImage: vi.fn() };
    made = png;
    vi.stubGlobal(
      "Image",
      class {
        src = "";
        get naturalWidth() {
          return size[0];
        }
        get naturalHeight() {
          return size[1];
        }
        decode = () => decode();
      },
    );
    vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation(function (
      this: HTMLCanvasElement,
    ) {
      canvas = this;
      return brush as never;
    });
    vi.spyOn(HTMLCanvasElement.prototype, "toDataURL").mockImplementation(() => made);
  });

  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  const drawnAt = () => [canvas?.width, canvas?.height];
  const asked = () =>
    reads("brainsty")["links.getPreview"].run({ id: "a.svg" }, new AbortController().signal);

  it("reaches the plugin as the PNG drawn of it, never as its file", async () => {
    for (const file of [svg, avif]) {
      call.mockResolvedValueOnce({ image: file });
      await expect(asked()).resolves.toEqual({ image: png });
    }
  });

  it("is null when it cannot be decoded, painted or written as a PNG", async () => {
    const spoiled = [
      () => {
        decode = () => Promise.reject(new Error("broken"));
      },
      () => {
        brush = null;
      },
      () => {
        made = "data:,";
      },
    ];
    for (const spoil of spoiled) {
      decode = async () => undefined;
      brush = { drawImage: vi.fn() };
      made = png;
      spoil();
      call.mockResolvedValueOnce({ image: svg });
      await expect(asked()).resolves.toBeNull();
    }
  });

  it("is null when its drawing takes too long", async () => {
    vi.useFakeTimers();
    decode = () => new Promise(() => undefined);
    const got = drawnHere({ image: svg });
    await vi.advanceTimersByTimeAsync(4_000);
    await expect(got).resolves.toBeNull();
  });

  it("fits 640, growing a vector and never a raster, and refuses a raster too large", async () => {
    await drawnHere({ image: svg });
    expect(drawnAt()).toEqual([640, 320]);
    await drawnHere({ image: avif });
    expect(drawnAt()).toEqual([200, 100]);
    size = [100_000, 50_000];
    await drawnHere({ image: svg });
    expect(drawnAt()).toEqual([640, 320]);
    await expect(drawnHere({ image: avif })).resolves.toBeNull();
    size = [0, 0];
    await drawnHere({ image: svg });
    expect(drawnAt()).toEqual([640, 640]);
  });

  it("leaves what Rust drew, a null and other calls as they were", async () => {
    for (const said of [{ image: "data:image/jpeg;base64,AA==" }, null]) {
      await expect(drawnHere(said)).resolves.toBe(said);
    }
    call.mockResolvedValueOnce({ image: svg });
    await expect(
      reads("brainsty")["links.getFile"].run({ id: "a.svg" }, new AbortController().signal),
    ).resolves.toEqual({ image: svg });
    expect(canvas).toBeUndefined();
  });
});
