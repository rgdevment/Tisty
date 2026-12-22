import type { OpenPlugin, RefusalData } from "tisty-api";
import { callToken, pluginCall, pluginCancel } from "../api/plugins";
import { NUMBERS } from "./api";
import { BridgeRefusal, type Methods, type Refusal } from "./bridge";
import { seen } from "./linksSeen";
import { told } from "./wrote";

export const READS = {
  "tasks.list": "tasks.read",
  "tasks.get": "tasks.read",
  "tasks.listLists": "tasks.read",
  "docs.list": "docs.read",
  "docs.listFolders": "docs.read",
  "docs.read": "docs.read",
  "tasks.search": "tasks.read",
  "docs.search": "docs.read",
  "docs.blocks": "docs.read",
  "links.network": "links.read",
  "links.card": "links.read",
  "files.facts": "links.read",
  "files.thumb": "links.read",
  "platform.wsl.list": "platform.wsl",
  "sync.status": "sync.status",
  "settings.get": "settings.own",
  "linked.list": "linked.read",
  "linked.get": "linked.read",
  "tasks.listRecords": "tasks.journal",
  "tasks.listNotes": "tasks.journal",
  "agents.listSessions": "agents.sessions",
  "agents.state": "agents.read",
  "agents.rows": "agents.read",
  "agents.waiting": "agents.read",
  "agents.readers": "agents.read",
  "agents.plan": "agents.read",
  "agents.meters": "agents.read",
  "agents.get": "agents.read",
  "agents.getDiff": "agents.resolve",
  "agents.getCopy": "agents.resolve",
} as const;

const BESIDE: Readonly<Record<string, string>> = {
  "docs.list": "docs.private",
  "docs.read": "docs.private",
  "docs.search": "docs.private",
  "docs.blocks": "docs.private",
};

// The plugin's own store: written by Tisty in Rust, so these too are only passed along.
export const KEEPS = {
  "store.get": "store.own",
  "store.set": "store.own",
  "store.delete": "store.own",
  "store.keys": "store.own",
} as const;

// Sent by Tisty in Rust, only to the hosts approved: no plugin's frame reaches the network itself.
export const SENDS = {
  "network.fetch": "network",
} as const;

// Written by Tisty in Rust as this computer's agent, held to its door; the person is told of each.
export const WRITES = {
  "tasks.create": "tasks.write",
  "tasks.update": "tasks.write",
  "tasks.steps": "tasks.write",
  "tasks.note": "tasks.write",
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
} as const;

const isRefusal = (word: unknown): word is Refusal =>
  typeof word === "string" && Object.prototype.hasOwnProperty.call(NUMBERS, word);

type Said = { code: number; message: unknown; data?: RefusalData[keyof RefusalData] };

const isSaid = (error: unknown): error is Said =>
  typeof error === "object" && typeof (error as Said | null)?.code === "number";

export function refusalOf(error: unknown): BridgeRefusal {
  if (isRefusal(error)) return new BridgeRefusal(error);
  if (!isSaid(error) || !isRefusal(error.message)) return new BridgeRefusal("failed");
  return new BridgeRefusal(error.message, { data: error.data });
}

export function refused(error: unknown): never {
  throw refusalOf(error);
}

export function called(plugin: string, name: string, args: unknown, signal?: AbortSignal) {
  const call = callToken();
  const stop = () => void pluginCancel(plugin, call).catch(() => undefined);
  signal?.addEventListener("abort", stop, { once: true });
  return pluginCall(plugin, name, args, call)
    .then((value) => {
      const task = name in WRITES ? (value as { id?: unknown } | null)?.id : undefined;
      if (typeof task === "string") told(plugin, task);
      return seen(name, value);
    }, refused)
    .finally(() => signal?.removeEventListener("abort", stop));
}

// Reach is judged in Rust on what it loads, so these grants carry no `within` of their own.
export function reads(plugin: string): Methods {
  const methods: Record<string, Methods[string]> = {};
  const all = { ...READS, ...KEEPS, ...SENDS, ...WRITES, ...DRAFTS };
  for (const [name, permission] of Object.entries(all)) {
    methods[name] = {
      permission,
      beside: BESIDE[name],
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
