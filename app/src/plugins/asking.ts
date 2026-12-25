import { useSyncExternalStore } from "react";
import type {
  AgentsCreateHookArgs,
  AgentsCreateSkillArgs,
  HookEvent,
  HookPlace,
  HookTools,
  Lacks,
} from "tisty-api";
import type { Line } from "../api/linkedFiles";
import type { OpenPlugin } from "../api/pluginOpened";
import type { FormMade, FormSaved } from "../api/plugins";
import { BridgeRefusal } from "./bridge";

// One file or folder outside Tisty a plugin asks for: the name its manifest gives it, and where that is on this computer.
export interface Target {
  readonly pattern: string;
  readonly at: string;
  // Other patterns of the same question whose yes reaches this one too.
  readonly inside: readonly string[];
}

export const reached = (one: Target, marked: { includes(pattern: string): boolean }) =>
  marked.includes(one.pattern) || one.inside.some((wider) => marked.includes(wider));

export type NewHook = Omit<AgentsCreateHookArgs, "kind" | "key"> & { readonly kind: "new" };

export interface TargetsAsked {
  readonly kind: "targets";
  readonly plugin: string;
  readonly granted: readonly string[];
  readonly targets: readonly Target[];
}

// A file as it stands and as it would be left, for the person to see before it changes.
export interface WriteAsked {
  readonly kind: "write";
  readonly plugin: string;
  readonly does: "makes" | "changes" | "removes" | "takes" | "restores" | "adopts" | "keeps";
  readonly at: string;
  readonly title: string | null;
  readonly lines: readonly Line[];
  readonly onlyEndings: boolean;
  // The lines end another way too, beside what changes in them.
  readonly endings: boolean;
  // Longer than the lines shown of it.
  readonly cut?: boolean;
  // All that comes in, when it is too long to compare and the person has to read it.
  readonly whole?: string;
}

// A script to run once on this computer, whole.
export interface ProcessAsked {
  readonly kind: "process";
  readonly plugin: string;
  readonly name: string;
  // The program that runs it here.
  readonly with: string;
  readonly script: string;
  readonly lines: number;
  readonly seconds: number;
  // Set for a hook the person tries: it is a script of theirs, run here or in a WSL distribution.
  readonly hook?: { readonly distro: string | null };
}

export interface TogetherAsked {
  readonly kind: "together";
  readonly plugin: string;
  readonly files: readonly ({
    readonly ticket: string;
    readonly does: Exclude<WriteAsked["does"], "keeps">;
  } & Omit<WriteAsked, "kind" | "plugin" | "does">)[];
}

// A change to the rules and skills of agents: every file it writes, and whose words leave one.
// Why a file of the change stays as it is: other words are there, the person took it away, its agent is paused, it has
// no words, it is a link or cannot be read, or somebody changed it.
export type LeftFor = "asks" | "gone" | "paused" | "empty" | "shut" | "changed";

export interface Untouched {
  readonly at: string;
  readonly why: LeftFor;
}

export interface AgentsAsked {
  readonly kind: "agents";
  readonly plugin: string;
  readonly does: "applies" | "leaves" | "quits" | "leads" | "makes" | "copies" | "starts" | "moves";
  readonly title: string | null;
  // The assistant a rule or a skill is for; null for all of them.
  readonly to: string | null;
  readonly loses: readonly string[];
  // Folders whose copies Tisty stops keeping, and leaves there.
  readonly loose: readonly string[];
  readonly untouched: readonly Untouched[];
  // Whether the other computers take the change too.
  readonly everywhere: boolean;
  readonly rule: Omit<WriteAsked, "kind" | "plugin"> | null;
  readonly files: readonly ({ readonly assistant: string } & Omit<WriteAsked, "kind" | "plugin">)[];
}

// Why an agent the hook names does not take it.
export type HookIdle = Exclude<HookPlace["state"], "there" | "missing" | "astray">;

/** Marked at the yes to taking a hook out: the agents stay without the entry of their own that Tisty had taken. */
export const LEAVES_OUT = "leaves-out";

// A script the agents of this computer would run: shown whole, with every file that would name it or stop naming it.
export interface HookAsked {
  readonly kind: "hook";
  readonly plugin: string;
  readonly does: "makes" | "brings" | "registers" | "unregisters";
  readonly name: string;
  readonly script: string | null;
  readonly event: HookEvent;
  readonly tools: HookTools;
  readonly seconds: number;
  readonly agents: readonly string[];
  // Where the script it brings is.
  readonly source: string | null;
  readonly distro: string | null;
  readonly came: { readonly via: string | null; readonly at: string } | null;
  // The kind of script nothing here runs.
  readonly needs: string | null;
  readonly warns: readonly ("third-party" | "speaks" | "beside")[];
  readonly everywhere: boolean;
  // Whether agents may work in Tisty: with it shut, the hook lets every call through.
  readonly door: boolean;
  readonly files: readonly {
    readonly agent: string;
    readonly at: string;
    readonly does: "writes" | "leaves" | "returns" | "stays";
    readonly raw: string | null;
  }[];
  readonly idle: readonly { readonly agent: string; readonly why: HookIdle }[];
}

// Tisty's own form for a new skill or hook, with what the plugin told filled in. The person may change all of it, and
// `save` makes it.
export type FormAsked = {
  readonly kind: "form";
  readonly plugin: string;
  save(saved: FormSaved): Promise<FormMade>;
} & (
  | { readonly makes: "skill"; readonly told: AgentsCreateSkillArgs }
  | { readonly makes: "hook"; readonly told: NewHook }
);

// An agent's own entry of a hook Tisty runs now: taken out of its file, put back, or left out for good.
export interface EntryAsked {
  readonly kind: "entry";
  readonly plugin: string;
  readonly does: "takes" | "returns" | "forgets";
  // The agent, as the person knows it.
  readonly name: string;
  readonly at: string;
  readonly raw: string;
  readonly script: string;
  readonly codex: boolean;
}

// Tisty's own dialog to bring what the agents have; `brought` hears how many came in: none when it could not be done.
export interface ImportAsked {
  readonly kind: "import";
  readonly plugin: string;
  brought(many: number): void;
}

export class LeftOut extends Error {
  constructor(readonly tickets: readonly string[]) {
    super("some files were not written");
  }
}

export interface PermissionAsked {
  readonly kind: "permission";
  readonly plugin: string;
  readonly lacks: Lacks;
  readonly folders: readonly string[];
}

// Which plugin asks and who answers for it: its name alone could be any other's.
export interface AskedBy {
  readonly from: Pick<OpenPlugin, "id" | "provenance">;
}

export type Asked = AskedBy &
  (
    | TargetsAsked
    | WriteAsked
    | ProcessAsked
    | TogetherAsked
    | PermissionAsked
    | AgentsAsked
    | HookAsked
    | FormAsked
    | EntryAsked
    | ImportAsked
  );

// What the person left marked; null when they said no or the plugin went away first.
export type Answer = readonly string[] | null;

export interface Question {
  readonly asked: Asked;
  no(): void;
  // Does what the person said yes to. When it fails the question stays, so they see it did not happen.
  yes(marked: readonly string[]): Promise<void>;
}

let question: Question | null = null;
const listeners = new Set<() => void>();

function put(next: Question | null) {
  question = next;
  for (const one of listeners) one();
}

export const isAsked = (asked: Asked) => question?.asked === asked;

const covered = () => document.querySelector('[aria-modal="true"]') !== null;

// Only the person answers, and to one question at a time: a second one, or one that would come up under or over
// another dialog, is refused and never queued.
export function askPerson(
  asked: Asked,
  act: (marked: readonly string[]) => Promise<void>,
  signal?: AbortSignal,
): Promise<Answer> {
  if (question || covered()) return Promise.reject(new BridgeRefusal("busy"));
  if (signal?.aborted) return Promise.resolve(null);
  return new Promise((done) => {
    let acting = false;
    const shut = () => {
      if (question !== mine) return false;
      signal?.removeEventListener("abort", gone);
      put(null);
      return true;
    };
    const gone = () => {
      if (!acting && shut()) done(null);
    };
    const mine: Question = {
      asked,
      no() {
        if (!acting && shut()) done(null);
      },
      async yes(marked) {
        if (acting || question !== mine) return;
        acting = true;
        try {
          await act(marked);
        } catch (problem) {
          acting = false;
          if (signal?.aborted) gone();
          throw problem;
        }
        if (shut()) done(marked);
      },
    };
    signal?.addEventListener("abort", gone, { once: true });
    put(mine);
  });
}

// One question of a plugin at a time, whichever of its frames asks, until what the person said is done.
const busy = new Set<string>();

export async function oneAtATime<T>(plugin: string, run: () => Promise<T>): Promise<T> {
  if (busy.has(plugin)) throw new BridgeRefusal("busy");
  busy.add(plugin);
  try {
    return await run();
  } finally {
    busy.delete(plugin);
  }
}

const now = () => question;

export function useQuestion(): Question | null {
  return useSyncExternalStore(
    (changed) => {
      listeners.add(changed);
      return () => listeners.delete(changed);
    },
    now,
    now,
  );
}
