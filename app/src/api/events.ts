import { type Event, emit, listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { NoticeOpens } from "tisty-api";
import type { CaptureHanded } from "../plugins/captures";
import type { Changes } from "../plugins/events";
import type { Freeing } from "./attachments";
import type { PluginRun } from "./plugins";
import type { SealTold } from "./sync";
import type { Priority } from "./tasks";

export type Stage = "log" | "papers" | "attachments" | "uploading";

export interface Up {
  part: number;
  sent: number;
  weighs: number;
}

export interface Saved {
  kinds: string[];
  tasks: Record<string, Changes>;
  docs: string[];
}

export interface Bringing {
  stage: Stage;
  done: number;
  whole: number;
  joining?: boolean;
  up?: Up;
}

export interface Afoot {
  stage: "packing" | "landing";
  far: number;
  done: number;
  whole: number;
}

export interface Underway {
  stage: "getting" | "installing";
  far: number;
}

export interface Erased {
  gone: number;
  of: number;
}

export interface Along {
  done: number;
  whole: number;
}

// Every word a window hears, by name, as `app/src-tauri/src/to_window.rs` sends it.
export interface Told {
  agentsDoor: null;
  agentsTurned: null;
  bringing: Bringing;
  brought: unknown;
  blockWritten: { via: string; title: string };
  pluginCapture: CaptureHanded;
  pluginDoc: { plugin: string; doc: string };
  pluginFell: readonly string[];
  pluginItems: null;
  pluginTrees: null;
  pluginTask: { plugin: string; task: string };
  pluginRuns: readonly PluginRun[];
  pluginSettings: string;
  pluginPermission: string | null;
  pluginsChanged: { plugin: string | null; taken: string | null; stopped: boolean };
  pluginNotice: { plugin: string; open: NoticeOpens | null };
  calendar: null;
  carried: string;
  carrying: Afoot;
  chime: unknown;
  closing: null;
  blockLeaving: number;
  door: { door: string; again: boolean };
  ending: number;
  freeing: Freeing;
  guideReady: string;
  help: null;
  keeping: null;
  "paste-plainly": null;
  whole: null;
  jotted: null;
  linkquestion: null;
  material: boolean;
  moving: Along;
  parting: null;
  rung: null;
  brain: null;
  relayed: string;
  saved: Saved;
  sealing: SealTold | null;
  showdoc: string;
  showtask: null;
  sow: Priority | null;
  stirred: unknown;
  told: null;
  unstuck: null;
  updating: Underway;
  "view-edit": null;
  wiping: Erased;
  withdrawn: null;
}

// Said by one window to the others, never by the core.
export interface FromWindow {
  captured: null;
  capturing: string;
  jotted: null;
  pluginTried: string;
  pluginWanted: string;
  stirred: null;
}

export type Heard = Told & Omit<FromWindow, keyof Told>;

export const onTold = <W extends keyof Heard>(
  word: W,
  then: (said: Event<Heard[W]>) => void,
): Promise<UnlistenFn> => listen<Heard[W]>(word, then);

export const onToldHere = <W extends keyof Heard>(
  word: W,
  then: (said: Event<Heard[W]>) => void,
): Promise<UnlistenFn> => getCurrentWindow().listen<Heard[W]>(word, then);

// The page's own focus event is not enough: it never comes when the focus lands inside a plugin's frame.
export const onFocused = (then: () => void): Promise<UnlistenFn> => listen("tauri://focus", then);

export const tellWindows = <W extends keyof FromWindow>(
  word: W,
  said?: FromWindow[W],
): Promise<void> => emit(word, said);
