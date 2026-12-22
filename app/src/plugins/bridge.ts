import type { Lacks, Refusal, Refused } from "tisty-api";
import { type Why, wordsOf } from "./saying";

export const BRIDGE_VERSION = 1;
export const CALL_TIMEOUT_MS = 10_000;
export const MOST_PENDING = 32;
export const MOST_PER_SECOND = 200;
const LONGEST_METHOD = 64;
const LARGEST_MESSAGE = 1_000_000;

export type { Refusal };

// What a plugin fails at, as Rust's health counts it: never what Tisty refused it.
export type Fault = "silent" | "unreadable" | "flooded" | "navigated";

export class BridgeRefusal extends Error {
  readonly code: Refusal;
  readonly lacks?: Lacks;
  readonly why?: Why;

  constructor(code: Refusal, lacks?: Lacks, why?: Why) {
    super(code);
    this.code = code;
    this.lacks = lacks;
    this.why = why;
  }
}

export interface Grant {
  permission: string;
  within?: readonly string[];
}

export type Grants = ReadonlyMap<string, Grant>;

export type Waiting = <T>(asked: Promise<T>) => Promise<T>;

export interface Method {
  permission: string;
  beside?: string;
  free?: true;
  // Waits on the person, so no clock runs: it ends when they answer or the bridge stops.
  patient?: true;
  longestAnswer?: number;
  // Aborted when the call runs out of time or the bridge stops, so the work behind it can stop too. What is run
  // through `waiting` holds the clock of whatever Tisty awaits from the plugin: only a question on screen does.
  run(args: unknown, signal?: AbortSignal, waiting?: Waiting): Promise<unknown>;
  reach?(args: unknown): string | undefined;
}

export type Methods = Readonly<Record<string, Method>>;

export interface Wiring {
  methods: Methods;
  grants: Grants;
  off?: readonly string[];
  acting?: () => boolean;
  onLacking?: (method: string, args: unknown, lacks: Lacks) => void;
  timeoutMs?: number;
  mostPending?: number;
  mostPerSecond?: number;
  // With the fault when the plugin broke the bridge; without one when the window let it go.
  onStopped?: (fault?: Fault) => void;
}

export interface Bridge {
  call(method: string, args?: unknown, withinMs?: number): Promise<unknown>;
  stop(): void;
  readonly stopped: boolean;
  // Whether the plugin ever sent a message: only one that talks to Tisty is expected to answer it.
  readonly heard: boolean;
}

type Reply = { ok: true; value: unknown } | Refused;
type Unsaid = { ok: true; value: unknown } | (Omit<Refused, "said"> & { why?: Why });

function narrowed(declared?: readonly string[], approved?: readonly string[]) {
  if (!declared) return approved;
  if (!approved) return declared;
  return declared.filter((one) => approved.includes(one));
}

export function granted(declared: readonly Grant[], approved: readonly Grant[]): Grants {
  const kept = new Map<string, Grant>();
  for (const asked of declared) {
    const yes = approved.find((one) => one.permission === asked.permission);
    if (!yes) continue;
    const within = narrowed(asked.within, yes.within);
    kept.set(
      asked.permission,
      within ? { permission: asked.permission, within } : { permission: asked.permission },
    );
  }
  return kept;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

class Flooded extends Error {}

function encoded(value: unknown, longest = LARGEST_MESSAGE): string {
  const text = JSON.stringify(value ?? null);
  if (text === undefined || text.length > longest) throw new BridgeRefusal("invalid");
  return text;
}

// What the plugin sends is JSON text, so its size is known before anything walks it.
function decoded(text: unknown): unknown {
  if (text === undefined) return null;
  if (typeof text !== "string") throw new BridgeRefusal("invalid");
  if (text.length > LARGEST_MESSAGE) throw new Flooded();
  return JSON.parse(text);
}

function allowed(method: Method, grant: Grant, args: unknown) {
  if (!grant.within) return true;
  const reached = method.reach?.(args);
  return reached !== undefined && grant.within.includes(reached);
}

export const ungranted = (permission: string, off: readonly string[] = []): Lacks => ({
  by: "person",
  permission,
  ask: off.includes(permission) ? "settings" : "never",
});

function refusedAs(error: unknown): Unsaid {
  if (!(error instanceof BridgeRefusal)) return { ok: false, error: "failed" };
  const { code, lacks, why } = error;
  return { ok: false, error: code, ...(lacks && { lacks }), ...(why && { why }) };
}

function worded(unsaid: Unsaid): Reply {
  if (unsaid.ok) return unsaid;
  const { why, ...refused } = unsaid;
  return { ...refused, said: wordsOf(refused.error, refused.lacks, why) };
}

function cutOff<T>(work: Promise<T>, ms: number): Promise<T> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const late = new Promise<never>((_, refuse) => {
    timer = setTimeout(() => refuse(new BridgeRefusal("timeout")), ms);
  });
  return Promise.race([work, late]).finally(() => clearTimeout(timer));
}

export function openBridge(port: MessagePort, wiring: Wiring): Bridge {
  const timeoutMs = wiring.timeoutMs ?? CALL_TIMEOUT_MS;
  const mostPending = wiring.mostPending ?? MOST_PENDING;
  const mostPerSecond = wiring.mostPerSecond ?? MOST_PER_SECOND;
  let second = 0;
  let heardThisSecond = 0;
  const waiting = new Map<
    number,
    {
      done: (value: unknown) => void;
      refuse: (why: BridgeRefusal) => void;
      timer: ReturnType<typeof setTimeout>;
    }
  >();
  // While the person answers a question of this plugin, what Tisty awaits from it waits too: the plugin may be
  // waiting for that answer itself, and their reading time is no silence of its own.
  let withPerson = 0;
  const held = new Set<() => void>();
  const unanswered = new Set<number>();
  const halting = new Set<AbortController>();
  let running = 0;
  let asked = 0;
  let stopped = false;
  let heard = false;

  const send = (message: unknown) => {
    if (!stopped) port.postMessage(message);
  };

  const outcome = async (
    work: Promise<unknown>,
    halt: AbortController,
    { patient, longestAnswer }: Pick<Method, "patient" | "longestAnswer">,
  ): Promise<Unsaid> => {
    try {
      const value = await (patient ? work : cutOff(work, timeoutMs));
      return { ok: true, value: encoded(value, longestAnswer) };
    } catch (error) {
      if (error instanceof BridgeRefusal && error.code === "timeout") halt.abort();
      return refusedAs(error);
    }
  };

  const onPerson: Waiting = async (asked) => {
    withPerson += 1;
    try {
      return await asked;
    } finally {
      withPerson -= 1;
      if (withPerson === 0) {
        const again = [...held];
        held.clear();
        for (const one of again) one();
      }
    }
  };

  const answer = async (data: Record<string, unknown>) => {
    const id = data.id;
    if (typeof id !== "number" || !Number.isSafeInteger(id) || id < 0 || unanswered.has(id)) return;
    let args: unknown;
    const reply = (said: Unsaid) => {
      unanswered.delete(id);
      send({ kind: "reply", id, ...worded(said) });
      if (!said.ok && said.lacks) wiring.onLacking?.(String(data.method), args, said.lacks);
    };
    unanswered.add(id);
    if (running >= mostPending) return reply({ ok: false, error: "busy" });
    const name = data.method;
    if (typeof name !== "string" || name.length > LONGEST_METHOD)
      return reply({ ok: false, error: "invalid" });
    const method = Object.prototype.hasOwnProperty.call(wiring.methods, name)
      ? wiring.methods[name]
      : undefined;
    if (!method) return reply({ ok: false, error: "unknown" });
    try {
      args = decoded(data.args);
    } catch (error) {
      if (error instanceof Flooded) return end("unreadable");
      return reply({ ok: false, error: "invalid" });
    }
    if (!method.free) {
      const { permission, beside } = method;
      const grant = wiring.grants.get(permission) ?? (beside && wiring.grants.get(beside));
      if (!grant) {
        const lacking = [permission, beside].find((one) => one && wiring.off?.includes(one));
        return reply(
          refusedAs(new BridgeRefusal("denied", ungranted(lacking ?? permission, wiring.off))),
        );
      }
      if (!allowed(method, grant, args)) return reply({ ok: false, error: "denied" });
    }
    running += 1;
    const halt = new AbortController();
    halting.add(halt);
    const work = Promise.resolve().then(() => method.run(args, halt.signal, onPerson));
    // A run that outlives its time limit keeps its slot until it really ends.
    const release = () => {
      running -= 1;
      halting.delete(halt);
    };
    work.then(release, release);
    reply(await outcome(work, halt, method));
  };

  const settle = (data: Record<string, unknown>) => {
    const id = data.id;
    if (typeof id !== "number") return;
    const pending = waiting.get(id);
    if (!pending) return;
    waiting.delete(id);
    clearTimeout(pending.timer);
    if (data.ok !== true) return pending.refuse(new BridgeRefusal("failed"));
    try {
      pending.done(decoded(data.value));
    } catch (error) {
      if (error instanceof Flooded) {
        pending.refuse(new BridgeRefusal("stopped"));
        return end("unreadable");
      }
      pending.refuse(new BridgeRefusal("invalid"));
    }
  };

  const flooding = () => {
    const now = Math.floor(Date.now() / 1000);
    if (now !== second) {
      second = now;
      heardThisSecond = 0;
    }
    heardThisSecond += 1;
    return heardThisSecond > mostPerSecond;
  };

  port.onmessage = (event: MessageEvent) => {
    if (stopped) return;
    if (flooding()) return end("flooded");
    heard = true;
    if (!isRecord(event.data)) return;
    if (event.data.kind === "call") void answer(event.data);
    else if (event.data.kind === "reply") settle(event.data);
  };

  const bridge: Bridge = {
    get stopped() {
      return stopped;
    },
    get heard() {
      return heard;
    },
    call(method, args, withinMs = timeoutMs) {
      if (stopped) return Promise.reject(new BridgeRefusal("stopped"));
      if (waiting.size >= mostPending) return Promise.reject(new BridgeRefusal("busy"));
      let body: string;
      try {
        body = encoded(args);
      } catch (error) {
        return Promise.reject(error);
      }
      asked += 1;
      const id = asked;
      return new Promise((done, refuse) => {
        const late = () => {
          if (withPerson > 0) return void held.add(restart);
          waiting.delete(id);
          refuse(new BridgeRefusal("timeout"));
        };
        const restart = () => {
          const pending = waiting.get(id);
          if (pending) pending.timer = setTimeout(late, withinMs);
        };
        waiting.set(id, { done, refuse, timer: setTimeout(late, withinMs) });
        send({ kind: "call", id, method, args: body });
      });
    },
    stop() {
      end();
    },
  };

  function end(fault?: Fault) {
    if (stopped) return;
    stopped = true;
    for (const pending of waiting.values()) {
      clearTimeout(pending.timer);
      pending.refuse(new BridgeRefusal("stopped"));
    }
    waiting.clear();
    held.clear();
    for (const halt of halting) halt.abort();
    halting.clear();
    port.onmessage = null;
    port.close();
    wiring.onStopped?.(fault);
  }
  return bridge;
}
