import { invoke } from "@tauri-apps/api/core";
import type { Answered, BarPlace, Body, Lacks, SaveKind } from "tisty-api";
import { PLUGINS } from "../featureFlags";
import type { CaptureEnded, CaptureModes } from "../plugins/captures";
import type { Official } from "../plugins/went";
import type { NewHook, Whom } from "./linkedFiles";
import type { OpenPlugin } from "./pluginOpened";

export interface ProcessRan {
  readonly code: number | null;
  readonly error: Body;
  readonly timedOut: boolean;
  readonly tookMs: number;
}

// `needs` is the kind of script nothing there runs.
export interface HookRan extends ProcessRan {
  readonly needs: string | null;
}

export type { Body, DocCard, DocRead, StepCard, TaskCard, TaskRead } from "tisty-api";

export const pluginsHear = (kinds: readonly string[]): Promise<void> =>
  invoke("plugins_hear", { kinds });

// Unique across windows, which share Rust's count of calls; getRandomValues works outside a secure context too.
export const callToken = (): string =>
  Array.from(crypto.getRandomValues(new Uint8Array(16)), (one) =>
    one.toString(16).padStart(2, "0"),
  ).join("");

// Rust holds what each plugin was approved for and answers only within that reach.
// `call` names this one call, so the window can stop it in Rust once it stops waiting.
export const pluginCall = (id: string, method: string, args: unknown, call: string = callToken()) =>
  invoke<unknown>("plugin_call", { id, call, method, args: args ?? null });

export const pluginStanding = (id: string, method: string, path?: string): Promise<Lacks | null> =>
  invoke("plugin_standing", { id, method, path: path ?? null });

export interface FolderKept {
  readonly folder: string;
  readonly ask: Lacks["ask"] | null;
}

export const pluginFoldersKept = (
  id: string,
  behind: { readonly method?: string; readonly path?: string } = {},
): Promise<readonly FolderKept[]> =>
  invoke("plugin_folders_kept", {
    id,
    method: behind.method ?? null,
    path: behind.path ?? null,
  });

export const pluginKnock = (id: string, path?: string): Promise<void> =>
  invoke("plugin_knock", { id, path: path ?? null });

export const openFilesSettings = (): Promise<void> => invoke("open_files_settings");

export type SettingValue = boolean | string | number | null;
export type SettingsHeld = Readonly<Record<string, SettingValue>>;

// The person's choices: only the window writes them, and Rust takes only what the plugin's schema takes.
export const pluginSettings = (id: string): Promise<SettingsHeld> =>
  invoke("plugin_settings", { id });

export const pluginSettingSet = (
  id: string,
  setting: string,
  value: SettingValue,
): Promise<SettingsHeld> => invoke("plugin_setting_set", { id, setting, value });

/** Null lets go of it. What comes back says only whether there is one. */
export const pluginSecretSet = (
  id: string,
  setting: string,
  value: string | null,
): Promise<SettingsHeld> => invoke("plugin_secret_set", { id, setting, value });

/** The ids of the lists the plugin reads or writes tasks in. */
export const pluginSettingLists = (id: string): Promise<string[]> =>
  invoke("plugin_setting_lists", { id });

export const pluginCancel = (id: string, call: string): Promise<void> =>
  invoke("plugin_cancel", { id, call });

// Only once the person said yes: Rust takes from these names no more than the installed package gives.
export const pluginLinkedApprove = (id: string, patterns: readonly string[]): Promise<void> =>
  invoke("plugin_linked_approve", { id, patterns });

// The yes to the proposal that ticket showed: Rust judges it all again and writes nothing else.
export const pluginLinkedYes = (id: string, ticket: string): Promise<void> =>
  invoke("plugin_linked_yes", { id, ticket });

export const pluginAgentsYes = (id: string, ticket: string): Promise<void> =>
  invoke("plugin_agents_yes", { id, ticket });

// What was made, and the files that were left as they were.
export interface AgentsWritten {
  readonly id: string | null;
  readonly left: readonly string[];
}

export const pluginAgentsWrite = (id: string, ticket: string): Promise<AgentsWritten> =>
  invoke("plugin_agents_write", { id, ticket });

export const pluginAgentsHook = (
  id: string,
  ticket: string,
  back: boolean,
): Promise<AgentsWritten> => invoke("plugin_agents_hook", { id, ticket, back });

// What the person saved in the form a plugin opened.
export type FormSaved =
  | { kind: "skill"; name: string; about: string; level: Whom; here: boolean }
  | { kind: "hook"; asked: NewHook }
  | { kind: "found"; key: string };

export interface FormMade {
  readonly id: string;
  readonly title: string;
  // Whether the plugin may read it, and so hear of it.
  readonly told: boolean;
}

export const pluginAgentsForm = (id: string, ticket: string, saved: FormSaved): Promise<FormMade> =>
  invoke("plugin_agents_form", { id, ticket, saved });

export const pluginAgentsEntry = (id: string, ticket: string): Promise<AgentsWritten> =>
  invoke("plugin_agents_entry", { id, ticket });

// The yes to trying the hook that ticket showed; `call` names the run, so the window can stop it.
export const pluginAgentsTry = (id: string, ticket: string, call: string): Promise<HookRan> =>
  invoke("plugin_agents_try", { id, ticket, call });

// What the person approved, and where it is on this computer: null when it has no such place now.
export interface LinkedApproval {
  readonly pattern: string;
  readonly at: string | null;
  // Other approved names that reach this one too: taken back alone, the plugin still gets to it.
  readonly inside: readonly string[];
}

export const pluginLinkedApproved = (id: string): Promise<readonly LinkedApproval[]> =>
  invoke("plugin_linked_approved", { id });

export const pluginLinkedWithdraw = (id: string, pattern: string): Promise<void> =>
  invoke("plugin_linked_withdraw", { id, pattern });

export const pluginsInForce = (): Promise<OpenPlugin[]> => invoke("plugins_in_force");

// The yes to the script that ticket showed, which runs now; `call` names the run, so the window can stop it.
export const pluginProcessYes = (id: string, ticket: string, call: string): Promise<ProcessRan> =>
  invoke("plugin_process_yes", { id, ticket, call });

export interface PluginRun {
  readonly run: string;
  readonly plugin: string;
  readonly name: string;
  readonly script: string;
}

export const pluginRuns = (): Promise<readonly PluginRun[]> => invoke("plugin_runs");

export const pluginRunStop = (run: string): Promise<void> => invoke("plugin_run_stop", { run });

export const pluginCopy = (
  id: string,
  content: { readonly text: string } | { readonly png: readonly number[] },
): Promise<null> => invoke("plugin_copy", { id, content });

export const pluginSave = (
  id: string,
  name: string,
  kind: SaveKind,
  bytes: readonly number[],
): Promise<Answered> => invoke("plugin_save", { id, name, kind, bytes });

// By document, the plugins its blocks may go to: Rust judges, and the window lends to nobody else but Tisty's own.
export const pluginBlocksLent = (
  files: readonly string[],
): Promise<Readonly<Record<string, readonly string[]>>> => invoke("plugin_blocks_lent", { files });

export const pluginBlockOrder = (): Promise<number> => invoke("plugin_block_order");

export interface PluginStarted {
  readonly source: string;
  readonly fence: string;
}

export const pluginStart = (
  plugin: string,
  create: string,
  start: string,
  tongue: string,
): Promise<PluginStarted> => invoke("plugin_start", { plugin, create, start, tongue });

// With the plugins flag off the command is not built, so nothing is open.
export const pluginsOpen = (): Promise<OpenPlugin[]> =>
  PLUGINS ? invoke<OpenPlugin[]>("plugins_open") : Promise.resolve([]);

// The officials the person turned off or removed, where plugins can run: none with the flag off.
export const officialsWent = (): Promise<readonly Official[]> =>
  PLUGINS ? invoke<readonly Official[]>("officials_went") : Promise.resolve([]);

// What the open plugins add to the quick capture: nothing with the flag off, as with every plugin.
export const pluginCaptures = (): Promise<readonly CaptureModes[]> =>
  PLUGINS ? invoke<readonly CaptureModes[]>("plugin_captures") : Promise.resolve([]);

// Settles once the plugin says it wrote the words; refused, they are still the person's to send again.
export const pluginCapture = (plugin: string, mode: string, text: string): Promise<void> =>
  invoke("plugin_capture", { plugin, mode, text });

// Said by the main window, which runs the plugin, for the capture that waits on it.
export const pluginCaptured = (ticket: string, ended: CaptureEnded): Promise<void> =>
  invoke("plugin_captured", { ticket, ended });

// Rust keeps each plugin's count of failures: it says whether to go on, stop it, or open it again from the installer.
export const pluginFailed = (
  id: string,
  fault: string,
): Promise<"again" | "stopped" | "restored"> => invoke("plugin_failed", { id, fault });

/** Whether it is out for failing or because the directory withdrew it, and not because the person turned it off or removed it. */
export const pluginStoppedByTisty = (id: string): Promise<boolean> =>
  invoke("plugin_stopped_by_tisty", { id });

export const pluginWorked = (id: string): Promise<void> => invoke("plugin_worked", { id });

/** What a plugin changed of one of its own entries; one it left as declared is not listed. */
export interface ItemNow {
  readonly plugin: string;
  readonly kind: "view" | "bar";
  readonly id: string;
  readonly hidden: boolean;
  readonly disabled: boolean;
  readonly active: boolean;
  readonly count: number;
}

export const pluginItems = (): Promise<ItemNow[]> => invoke("plugin_items");
export const pluginItemsForget = (id: string): Promise<void> =>
  invoke("plugin_items_forget", { id });

/** What a menu opens on, with the type each plugin that may read it knows it by; the others are left out. */
export interface Seen {
  readonly locked: boolean;
  readonly archived: boolean;
  readonly by: Readonly<Record<string, string | null>>;
}

export const pluginSees = (at: BarPlace, id: string): Promise<Seen> =>
  invoke("plugin_sees", { at, id });

export const pluginRound = (id: string): Promise<void> => invoke("plugin_round", { id });
export const pluginRoundHeld = (id: string): Promise<void> => invoke("plugin_round_held", { id });

// Rust holds which block a window opened: from there it only names what to do, and the text to write.
export type BlockAsked =
  | {
      kind: "open";
      paper: { id: string; file: string; title: string; place: string };
      at: number;
      nth: number;
      source: string;
      plugin: string;
      language: string;
    }
  | { kind: "write"; now: string; over?: string }
  | { kind: "accept"; now: string; over?: string }
  | { kind: "unsaved"; unsaved: boolean }
  | { kind: "answers" }
  | { kind: "heard"; round: number };

export const pluginBlock = (asked: BlockAsked): Promise<string | null> =>
  invoke("plugin_block", { asked });
