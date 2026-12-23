import type { FullData, PluginMethods, RefusalData } from "tisty-api";
import { type Bridge, BridgeRefusal, type Theirs } from "./bridge";

export const SHARE_METHODS = {
  create: "share.create",
  renew: "share.renew",
  delete: "share.delete",
  check: "share.check",
} as const;

type ShareMethod = (typeof SHARE_METHODS)[keyof typeof SHARE_METHODS];
type Asked<M extends ShareMethod> = PluginMethods[M]["args"];

export const SHARE_WITHIN_MS = 60_000;

const LONGEST_SHARE = 200;
const LONGEST_LINK = 2048;

type SaidByPlugin = "too-big" | "busy" | "full" | "absent";
export type ShareRefused = "denied" | "garbled" | "quota" | SaidByPlugin;

const SAID_BY_PLUGIN: readonly string[] = [
  "too-big",
  "busy",
  "full",
  "absent",
] satisfies SaidByPlugin[];
const QUOTA: FullData["kind"] = "quota";
const INSTANT = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d{1,3})?Z$/;

export class ShareRefusal extends Error {
  readonly code: ShareRefused;
  readonly untilAt?: string;

  constructor(code: ShareRefused, untilAt?: string) {
    super(code);
    this.code = code;
    if (untilAt !== undefined) this.untilAt = untilAt;
  }
}

export interface SharePass {
  id: string;
  hosts: readonly string[];
}

export interface Provider {
  id: string;
  bridge: Bridge;
}

export type Parcel = Asked<"share.create">;

export type Sent = PluginMethods["share.create"]["value"];

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function instant(said: unknown): string | undefined {
  return typeof said === "string" && INSTANT.test(said) && !Number.isNaN(Date.parse(said))
    ? said
    : undefined;
}

function refusedBy({ message, data }: Theirs): ShareRefusal {
  if (!SAID_BY_PLUGIN.includes(message)) return new ShareRefusal("garbled");
  const said: Partial<Record<keyof RefusalData["full"], unknown>> = isRecord(data) ? data : {};
  const code = message === "full" && said.kind === QUOTA ? "quota" : (message as SaidByPlugin);
  return new ShareRefusal(code, instant(said.untilAt));
}

async function asked<M extends ShareMethod>(
  provider: Provider,
  method: M,
  args: Asked<M>,
): Promise<unknown> {
  try {
    return await provider.bridge.call(method, args, SHARE_WITHIN_MS);
  } catch (error) {
    if (error instanceof BridgeRefusal && error.theirs) throw refusedBy(error.theirs);
    throw error;
  }
}

function admitted(provider: Provider, pass: SharePass) {
  if (provider.id !== pass.id || pass.hosts.length === 0) throw new ShareRefusal("denied");
}

function answered(said: unknown): Record<string, unknown> {
  if (!isRecord(said)) throw new ShareRefusal("garbled");
  return said;
}

function linkWithin(link: unknown, hosts: readonly string[]): string {
  if (typeof link !== "string" || link.length > LONGEST_LINK) throw new ShareRefusal("garbled");
  let address: URL;
  try {
    address = new URL(link);
  } catch {
    throw new ShareRefusal("garbled");
  }
  const plain =
    address.protocol === "https:" && !address.username && !address.password && !address.port;
  if (!plain || !hosts.includes(address.hostname)) throw new ShareRefusal("garbled");
  return address.href;
}

function shareId(share: unknown): string {
  if (typeof share !== "string" || share.length === 0 || share.length > LONGEST_SHARE)
    throw new ShareRefusal("garbled");
  return share;
}

export async function shareThrough(
  provider: Provider,
  pass: SharePass,
  parcel: Parcel,
): Promise<Sent> {
  admitted(provider, pass);
  const said = answered(await asked(provider, SHARE_METHODS.create, parcel));
  return { share: shareId(said.share), link: linkWithin(said.link, pass.hosts) };
}

export async function renewThrough(
  provider: Provider,
  pass: SharePass,
  share: string,
): Promise<string> {
  admitted(provider, pass);
  const said = answered(await asked(provider, SHARE_METHODS.renew, { share }));
  return linkWithin(said.link, pass.hosts);
}

export async function deleteThrough(provider: Provider, share: string): Promise<void> {
  const said = await asked(provider, SHARE_METHODS.delete, { share });
  if (said !== null) throw new ShareRefusal("garbled");
}

export async function liveThrough(
  provider: Provider,
  pass: SharePass,
  share: string,
): Promise<boolean> {
  admitted(provider, pass);
  const said = answered(await asked(provider, SHARE_METHODS.check, { share }));
  if (typeof said.live !== "boolean") throw new ShareRefusal("garbled");
  return said.live;
}
