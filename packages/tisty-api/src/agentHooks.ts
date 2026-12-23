import type { Body } from "./shapes";

// When a hook runs. `tools` other than "any" only goes with the two moments around a tool.
export type HookEvent = "start" | "prompt" | "before-tool" | "after-tool" | "stop";
export type HookTools = "any" | "shell" | "write" | "mcp";

// "changed" runs what was registered while its document says something newer. The last three cannot be registered here:
// words the person has not approved, another computer's, or one Agents does not carry.
export type HookState =
  | "registered"
  | "waiting"
  | "changed"
  | "not-agreed"
  | "placed-by-agent"
  | "elsewhere"
  | "away";

interface Trigger {
  readonly name: string;
  readonly event: HookEvent;
  readonly tools: HookTools;
  readonly timeoutSeconds: number;
  readonly agents: readonly string[];
}

// A hook Tisty holds, as a document of AGENTS.
export interface AgentHook extends Trigger {
  readonly id: string;
  readonly state: HookState;
  readonly everyone: boolean;
}

export type HookUnfit =
  | "moment"
  | "matcher"
  | "narrower"
  | "inline"
  | "variable"
  | "arguments"
  | "extension"
  | "missing"
  | "outside"
  | "too-big"
  | "not-text"
  | "secret"
  | "name-bad"
  | "name-taken";

// A hook already in the agents' own files. `unfit` says why it cannot be brought, and then `name` is empty. `command`
// and `matcher` come null when Tisty knows a secret in them.
export interface FoundHook {
  readonly key: string;
  readonly name: string;
  readonly command: string | null;
  readonly agents: readonly string[];
  readonly event: HookEvent | null;
  readonly tools: HookTools | null;
  readonly timeoutSeconds: number;
  readonly unfit: HookUnfit | null;
  readonly matcher: string | null;
  // What the matcher could be changed to.
  readonly fits: readonly string[];
  // Somebody else wrote it, it answers its agent by what it prints, or it looks for files beside it.
  readonly warns: readonly ("third-party" | "speaks" | "beside")[];
}

// How a hook stands in the file of one agent.
export interface HookPlace {
  readonly agent: string;
  readonly name: string;
  readonly at: string;
  readonly stands:
    | "there"
    | "missing"
    | "astray"
    | "apart"
    | "unread"
    | "puzzling"
    | "linked"
    | "no-moment"
    | "not-installed";
  // The command Tisty looked for in "not-installed", as "codex", and null otherwise.
  readonly sought: string | null;
  // The agent runs it only once the person approves it there too.
  readonly trustedByHand: boolean;
}

export interface HookLook extends Trigger {
  readonly id: string;
  // Null when Tisty knows a secret in it.
  readonly script: string | null;
  readonly state: HookState;
  // The copy that runs is still in Tisty's folder.
  readonly kept: boolean;
  // What its document says now, named as the `version` of a meter names what ran.
  readonly version: string | null;
  // The kind of script nothing on this computer runs, as "py".
  readonly needs: string | null;
  // Its words came from an agent's proposal the person approved; `via` names the assistant, or a plugin by its id.
  readonly came: { readonly via: string | null; readonly at: string } | null;
  readonly places: readonly HookPlace[];
  // Empty without "platform.wsl".
  readonly distros: readonly {
    readonly name: string;
    readonly state: "registered" | "changed" | "waiting";
    readonly kept: boolean;
  }[];
  // The entries it was brought from.
  readonly originals: readonly HookEntry[];
}

// An agent's own entry a hook was brought from. "offer" is the only one that can be taken out; "taken" and "put-back"
// are out, the second with nothing of Tisty's running in its place. "waiting" until the hook is registered, and any
// other says why Tisty leaves it alone.
export interface HookEntry {
  readonly agent: string;
  readonly at: string;
  readonly state:
    | "waiting"
    | "offer"
    | "taken"
    | "put-back"
    | "changed"
    | "twice"
    | "other-moment"
    | "script-changed"
    | "speaks"
    | "beside"
    | "link";
}

// How a try ended. `error` is what the script wrote as an error, empty when Tisty knows a secret in it. `needs` is the
// kind of script nothing in that distribution runs, as "py", and then it did not run.
export interface HookTried {
  readonly answer: "done" | "declined";
  readonly code: number | null;
  readonly error: Body | null;
  readonly timedOut: boolean;
  readonly tookMs: number | null;
  readonly needs: string | null;
}

export type NewHook = { readonly kind: "new" } & Partial<Trigger & { readonly everyone: boolean }>;

// Under "agents.hooks". A hook is a script an agent runs on this computer, so none is made or registered without the
// person's yes, to the script and the files Tisty shows them. "docs.read" has to reach its document. How often each one
// ran is in "agents.getMeters".
// Every one but the two that read, only within a second of a click or a key in the view that asks, or while one of its
// commands runs, and "denied" otherwise. Each click or key brings one question, and a yes makes room for one more.
export interface AgentsHooksMethods {
  "agents.listHooks":
    | {
        args: { kind: "tisty" };
        value: { readonly items: readonly AgentHook[]; readonly next: null };
      }
    | {
        args: { kind: "found" };
        value: { readonly items: readonly FoundHook[]; readonly next: null };
      };
  // `distro` names a WSL distribution and takes "platform.wsl": one that is not running is "closed", never started.
  "agents.getHook": { args: { id: string; distro?: string }; value: HookLook };
  // A new one, with a script that lets every call through, or one found in an agent's file by its `key`. Neither runs
  // until it is registered. "unfit" for a name taken. With anything of a new one missing Tisty opens its own form with
  // the rest filled in, and saving it is the yes: they may change all of it or bring one instead, and `id` is null too
  // when "docs.read" does not reach what was made.
  "agents.createHook": {
    args: NewHook | { kind: "found"; key: string };
    value: { readonly answer: "done" | "declined"; readonly id: string | null };
  };
  // Registers what its document says now in the agents it names, or takes it out of them. Taken out, the entries it was
  // brought from go back. With `distro` it does so there, and Windows starts the distribution if it was stopped.
  "agents.setHook": {
    args: { id: string; on: boolean; distro?: string };
    value: { readonly answer: "done" | "declined" };
  };
  // Runs it once for real, with a sample of what an agent would send, and registers nothing. The person reads the script
  // to its end every time, a notice with a button stops it while it runs, and it ends with the call. "missing" when
  // nothing here runs its kind of script. With `distro` it runs there, and Windows starts it if it was stopped; what it
  // runs there may last until the time of its hook is up even if stopped.
  "agents.runHook": { args: { id: string; distro?: string }; value: HookTried };
  // Takes out an entry the hook was brought from, once Tisty runs it, or puts it back. "forget" leaves out for good one
  // in "put-back". `agent` and `at` are as "agents.getHook" tells them. "unfit" for a state that does not allow it.
  "agents.setHookEntry": {
    args: { id: string; agent: string; at: string; do: "take" | "return" | "forget" };
    value: { readonly answer: "done" | "declined" };
  };
}

// Under "agents.import".
export interface AgentsImportMethods {
  // Opens Tisty's own dialog, where the person picks which rules, skills and memories of their agents to bring. The
  // plugin names no file and is told of none: only how many came in. "closed" until they turn Agents on here.
  "agents.openImport": {
    args: Record<string, never>;
    value: { readonly answer: "done" | "declined"; readonly brought: number };
  };
}
