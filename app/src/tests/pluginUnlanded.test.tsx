import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

type Port = {
  onmessage: ((event: { data: string }) => void) | null;
  postMessage(said: string): void;
};
const pages = vi.hoisted(() => [] as Port[]);
const ipc = vi.hoisted(() => ({
  copied: [] as string[],
  byTisty: false,
  asked: 0,
  failed: [] as string[],
  answers: [] as { done: (said: unknown) => void; refuse: (why: unknown) => void }[],
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));
vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({
  writeHtml: () => Promise.resolve(),
  writeText: (text: string) => {
    ipc.copied.push(text);
    return Promise.resolve();
  },
}));
vi.mock("../api/plugins", () => ({
  callToken: () => "token",
  pluginCall: () =>
    new Promise((done, refuse) => {
      ipc.answers.push({ done, refuse });
    }),
  pluginCancel: () => Promise.resolve(),
  pluginFailed: (_: string, fault: string) => {
    ipc.failed.push(fault);
    return Promise.resolve("again");
  },
  pluginStoppedByTisty: () => {
    ipc.asked += 1;
    return Promise.resolve(ipc.byTisty);
  },
}));

import { fill, t } from "../locales";
import { mountPlugin } from "../plugins/frame";
import { setOpen } from "../plugins/host";
import { reads } from "../plugins/methods";
import PluginWrote from "../plugins/PluginWrote";
import { letUnlandedGo } from "../plugins/unlanded";
import { keepsWords } from "../plugins/writing";
import { asksSure } from "../sure";

class Wire {
  port1: Port & { close(): void };
  port2: Port;
  constructor() {
    this.port1 = {
      onmessage: null,
      postMessage: (data) => this.port2.onmessage?.({ data }),
      close: () => undefined,
    };
    this.port2 = { onmessage: null, postMessage: (data) => this.port1.onmessage?.({ data }) };
    pages.push(this.port2);
  }
}

const DIARY = { id: "diary", name: "Diary", hears: [], granted: ["docs.write", "store.own"] };
const BUSY = { code: 2, message: "busy" };
const STOPPED = { code: 3, message: "stopped" };
let sure: string[] = [];
let agrees = true;

const page = (away?: () => boolean) => {
  const frame = mountPlugin(
    document.body,
    { id: "diary", page: "sheet" },
    {
      methods: reads("diary"),
      grants: new Map(DIARY.granted.map((permission) => [permission, { permission }])),
      away,
    },
  );
  const port = pages[pages.length - 1];
  let id = 0;
  const ask = (method: string, params: object) => {
    id += 1;
    port.postMessage(JSON.stringify({ jsonrpc: "2.0", id, method, params }));
  };
  return {
    frame,
    port,
    ask,
    entry: (text: string) => ask("docs.addEntry", { kind: "diary", text }),
  };
};

const turn = () => act(() => new Promise<void>((done) => setTimeout(done)));
const settles = async (how: "done" | "refuse", said: unknown = null) => {
  await turn();
  ipc.answers.shift()?.[how](said);
  await turn();
};
const note = () => document.querySelector<HTMLElement>("[data-unlanded]");
const copies = async () => {
  fireEvent.click(screen.getByRole("button", { name: t("copyIt") }));
  await turn();
};

beforeEach(() => {
  vi.stubGlobal("MessageChannel", Wire);
  setOpen([DIARY as unknown as OpenPlugin]);
  asksSure((said) => {
    sure.push(said);
    return Promise.resolve(agrees);
  });
  render(<PluginWrote />);
});

afterEach(() => {
  act(() => letUnlandedGo("diary"));
  cleanup();
  vi.unstubAllGlobals();
  setOpen([]);
  ipc.answers = [];
  ipc.copied = [];
  ipc.byTisty = false;
  ipc.asked = 0;
  ipc.failed = [];
  sure = [];
  agrees = true;
});

describe("a write Tisty could not make", () => {
  it("is told by Tisty, with its words, once its page is gone", async () => {
    const { frame, entry } = page();
    entry("It rained.");
    await turn();
    frame.stop();
    await settles("refuse", BUSY);

    expect(note()?.textContent).toContain(fill("pluginUnlanded", "Diary"));
    expect(note()?.textContent).toContain(t("pluginUnlandedWords"));
    await copies();
    expect(ipc.copied).toEqual(["It rained."]);
  });

  it("is told only to its page while the page is there", async () => {
    const { frame, entry } = page();
    entry("It rained.");
    await settles("refuse", BUSY);

    expect(note()).toBeNull();
    frame.stop();
  });

  it("is told by Tisty when the person left and the page is only saying its last words", async () => {
    let here = true;
    const { frame, entry } = page(() => !here);
    entry("It rained.");
    here = false;
    await settles("refuse", BUSY);

    expect(note()).not.toBeNull();
    frame.stop();
  });

  it("says nothing when it lands after its page is gone", async () => {
    const { frame, entry } = page();
    entry("It rained.");
    await turn();
    frame.stop();
    await settles("done", { id: "month", print: "p" });

    expect(note()).toBeNull();
  });

  it("says nothing of one ended because its plugin was let go", async () => {
    const { frame, entry } = page();
    entry("It rained.");
    await turn();
    frame.stop();
    await settles("refuse", { code: 3, message: "timeout" });

    expect(note()).toBeNull();
  });

  it("is told with every word that waited when it is Tisty who stopped the plugin, though its page still stood", async () => {
    ipc.byTisty = true;
    const { frame, entry } = page();
    for (const text of ["One.", "Two."]) entry(text);
    await turn();
    act(() => setOpen([]));
    await settles("refuse", STOPPED);
    frame.stop();
    await settles("refuse", STOPPED);

    expect(note()?.textContent).toContain(fill("pluginUnlanded", "Diary"));
    await copies();
    expect(ipc.copied).toEqual(["One.\n\nTwo."]);
  });

  it("says nothing of what waited when the person turned the plugin off or removed it", async () => {
    const { frame, entry } = page();
    for (const text of ["One.", "Two."]) entry(text);
    await turn();
    frame.stop();
    await settles("refuse", STOPPED);
    await settles("refuse", STOPPED);

    expect(ipc.asked).toBeGreaterThan(0);
    expect(note()).toBeNull();
  });

  it("is told when a page let go for a failure had it still waiting, without asking who stopped it", async () => {
    const { ask, entry, port } = page();
    entry("One.");
    entry("Two.");
    ask("store.set", { key: "draft", value: 1 });
    await turn();
    port.postMessage("{ not json");
    expect(ipc.failed).toEqual(["unreadable"]);
    await settles("refuse", STOPPED);
    await settles("refuse", STOPPED);

    await copies();
    expect(ipc.copied).toEqual(["One.\n\nTwo."]);
    expect(ipc.asked).toBe(0);
  });

  it("gives back every entry lost in the order they were written, in one note", async () => {
    const { frame, entry } = page();
    for (const text of ["One.", "Two.", "Three."]) entry(text);
    await turn();
    frame.stop();
    await settles("refuse", BUSY);
    await settles("done", null);
    await settles("refuse", BUSY);

    expect(document.querySelectorAll("[data-unlanded]")).toHaveLength(1);
    await copies();
    expect(ipc.copied).toEqual(["One.\n\nThree."]);
  });

  it("is forgotten when a later write of the same document or key lands", async () => {
    const { frame, ask } = page();
    ask("docs.update", { id: "doc-1", print: "p", text: "Old" });
    ask("docs.update", { id: "doc-1", print: "p", text: "New" });
    ask("store.set", { key: "draft", value: "old" });
    ask("store.set", { key: "draft", value: "new" });
    await turn();
    frame.stop();
    await settles("refuse", BUSY);
    await settles("refuse", BUSY);
    expect(note()).not.toBeNull();
    await settles("done", null);
    await settles("done", null);

    expect(note()).toBeNull();
  });

  it("offers nothing to copy for what is only the plugin's own", async () => {
    const { frame, ask } = page();
    ask("store.set", { key: "draft", value: { a: 1 } });
    await turn();
    frame.stop();
    await settles("refuse", BUSY);

    expect(note()?.textContent).toContain(t("pluginUnlandedWhy"));
    expect(screen.queryByRole("button", { name: t("copyIt") })).toBeNull();
  });

  it("leaves to the sheet the document whose words it still holds", async () => {
    const letGo = keepsWords("diary", "doc-1", () => true);
    const { frame, ask } = page();
    ask("docs.update", { id: "doc-1", print: "p", text: "Held" });
    await turn();
    frame.stop();
    await settles("refuse", BUSY);
    letGo();

    expect(note()).toBeNull();
  });

  it("asks before letting go of words nobody copied, and not after", async () => {
    const { frame, entry } = page();
    entry("It rained.");
    await turn();
    frame.stop();
    await settles("refuse", BUSY);
    const closes = () => fireEvent.click(screen.getByRole("button", { name: t("close") }));

    agrees = false;
    closes();
    await turn();
    expect(sure).toEqual([t("pluginUnlandedSure")]);
    expect(note()).not.toBeNull();

    await copies();
    closes();
    await waitFor(() => expect(note()).toBeNull());
    expect(sure).toHaveLength(1);
  });

  it("is still there when Tisty opens again", async () => {
    const { frame, entry } = page();
    entry("It rained.");
    await turn();
    frame.stop();
    await settles("refuse", BUSY);

    expect(localStorage.getItem("tisty.unlanded")).toContain("It rained.");
  });

  it("keeps what another window of Tisty put in the list meanwhile", async () => {
    const other = { plugin: "ideas", name: "Ideas", words: "Theirs.", over: null };
    act(() => {
      localStorage.setItem("tisty.unlanded", JSON.stringify({ all: [other] }));
      window.dispatchEvent(new StorageEvent("storage", { key: "tisty.unlanded" }));
    });
    cleanup();
    localStorage.setItem("tisty.unlanded", JSON.stringify({ all: [other, other] }));
    window.dispatchEvent(new StorageEvent("storage", { key: "tisty.unlanded" }));

    const { frame, entry } = page();
    entry("It rained.");
    await turn();
    frame.stop();
    await settles("refuse", BUSY);

    const { all } = JSON.parse(localStorage.getItem("tisty.unlanded") ?? "{}");
    expect(all.map((one: { words: string }) => one.words)).toEqual([
      "Theirs.",
      "Theirs.",
      "It rained.",
    ]);
    letUnlandedGo("ideas");
  });
});
