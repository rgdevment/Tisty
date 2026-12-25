import type { OpenPlugin } from "../api/pluginOpened";
import { callToken, pluginCall, pluginCancel } from "../api/plugins";
import { NUMBERS } from "./api";
import { BridgeRefusal, type Methods, PAGE_GONE, type Refusal } from "./bridge";
import { seen } from "./linksSeen";
import { drawnHere } from "./pictured";
import type { Reason } from "./saying";

export const READS = {
  "tasks.list": "tasks.read",
  "tasks.get": "tasks.read",
  "tasks.listLists": "tasks.read",
  "docs.list": "docs.read",
  "docs.listFolders": "docs.read",
  "docs.get": "docs.read",
  "tasks.search": "tasks.read",
  "docs.search": "docs.read",
  "docs.listBlocks": "docs.read",
  "links.getNetwork": "links.read",
  "links.getCard": "links.read",
  "links.getFile": "links.read",
  "links.getPreview": "links.read",
  "platform.listWsl": "platform.wsl",
  "sync.check": "sync.read",
  "settings.get": "settings.own",
  "linked.list": "linked.read",
  "linked.get": "linked.read",
  "tasks.listRecords": "tasks.journal",
  "tasks.listNotes": "tasks.journal",
  "agents.listSessions": "agents.sessions",
  "agents.check": "agents.read",
  "agents.list": "agents.read",
  "agents.getWaiting": "agents.read",
  "agents.getReaders": "agents.read",
  "agents.planSkill": "agents.read",
  "agents.getMeters": "agents.read",
  "agents.get": "agents.read",
  "agents.getDiff": "agents.resolve",
  "agents.getCopy": "agents.resolve",
  "agents.listHooks": "agents.hooks",
  "agents.getHook": "agents.hooks",
} as const;

const LONGEST_BOUNDED_IN_RUST = 32_000_000;
const LONGEST_ANSWER: Readonly<Record<string, number>> = {
  "links.getNetwork": LONGEST_BOUNDED_IN_RUST,
  "links.getPreview": LONGEST_BOUNDED_IN_RUST,
};

const BESIDE: Readonly<Record<string, string>> = {
  "docs.list": "docs.private",
  "docs.get": "docs.private",
  "docs.listFolders": "docs.private",
  "docs.search": "docs.private",
  "docs.listBlocks": "docs.private",
  "ui.setItems": "ui.views",
};

// The plugin's own store: written by Tisty in Rust, so these too are only passed along.
export const KEEPS = {
  "store.get": "store.own",
  "store.set": "store.own",
  "store.delete": "store.own",
  "store.list": "store.own",
} as const;

// Sent by Tisty in Rust, only to the hosts approved: no plugin's frame reaches the network itself.
export const SENDS = {
  "network.fetch": "network.fetch",
} as const;

// Written by Tisty in Rust as this computer's agent, held to its door; the person is told of each.
export const WRITES = {
  "tasks.create": "tasks.write",
  "tasks.addNote": "tasks.write",
} as const;

const LINKED = ["linked.status", "linked.read", "linked.write", "linked.resolve"] as const;

export const linkedOf = ({ granted, off }: Pick<OpenPlugin, "granted" | "off">) =>
  LINKED.find((one) => granted.includes(one)) ??
  LINKED.find((one) => off?.includes(one)) ??
  LINKED[0];

export const DRAFTS = {
  "docs.update": "docs.write",
  "docs.append": "docs.write",
  "docs.addEntry": "docs.write",
  "docs.create": "docs.write",
  "docs.unflag": "docs.write",
  "docs.moveEntry": "docs.write",
} as const;

// What a plugin shows of its own entries, held by Tisty in Rust and drawn by the window.
export const SHOWS = {
  "ui.setItems": "ui.bars",
  "tree.show": "ui.trees",
} as const;

const KEPT_BY_HAND: readonly string[] = ["store.set", "store.delete"];

export const writes = (name: string): boolean =>
  name in WRITES || name in DRAFTS || KEPT_BY_HAND.includes(name);

// Rust answers calls side by side, so two sent together could end with the older one written last.
const lineOf = (plugin: string, name: string): string | undefined =>
  writes(name) || name in KEEPS ? `plugin ${plugin} ${name.split(".")[0]}` : undefined;

const isRefusal = (word: unknown): word is Refusal =>
  typeof word === "string" && Object.prototype.hasOwnProperty.call(NUMBERS, word);

type Said = { code: number; message: unknown; data?: object; reason?: Reason };

const isSaid = (error: unknown): error is Said =>
  typeof error === "object" && typeof (error as Said | null)?.code === "number";

export function refusalOf(error: unknown): BridgeRefusal {
  if (isRefusal(error)) return new BridgeRefusal(error);
  if (!isSaid(error) || !isRefusal(error.message)) return new BridgeRefusal("failed");
  return new BridgeRefusal(error.message, { data: error.data, reason: error.reason });
}

export function refused(error: unknown): never {
  throw refusalOf(error);
}

export function called(plugin: string, name: string, args: unknown, signal?: AbortSignal) {
  const call = callToken();
  const stop = () => {
    // What was asked to be written before the person left the page is still theirs; Rust ends it if the plugin itself goes.
    if (signal?.reason === PAGE_GONE && writes(name)) return;
    void pluginCancel(plugin, call).catch(() => undefined);
  };
  signal?.addEventListener("abort", stop, { once: true });
  return pluginCall(plugin, name, args, call)
    .then(
      async (value) => seen(name, name === "links.getPreview" ? await drawnHere(value) : value),
      refused,
    )
    .finally(() => signal?.removeEventListener("abort", stop));
}

// Reach is judged in Rust on what it loads, so these grants carry no `within` of their own.
export function reads(plugin: string): Methods {
  const methods: Record<string, Methods[string]> = {};
  const all = { ...READS, ...KEEPS, ...SENDS, ...WRITES, ...DRAFTS, ...SHOWS };
  for (const [name, permission] of Object.entries(all)) {
    methods[name] = {
      permission,
      beside: BESIDE[name],
      line: lineOf(plugin, name),
      ...(writes(name) && { lasting: true as const }),
      longestAnswer: LONGEST_ANSWER[name],
      run: (args, signal) => called(plugin, name, args, signal),
    };
  }
  return methods;
}

export const CHECK_LINKED = "linked.check";

export const checks = (plugin: Pick<OpenPlugin, "id" | "granted" | "off">): Methods => ({
  [CHECK_LINKED]: {
    permission: linkedOf(plugin),
    run: (args, signal) => called(plugin.id, CHECK_LINKED, args, signal),
  },
});
