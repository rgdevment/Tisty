import { invoke } from "@tauri-apps/api/core";
import type { PluginLocale } from "tisty-api";
import type { OpenPlugin } from "./pluginOpened";

export type Class = "minimal" | "medium" | "risky" | "critical";

export type Provenance = "loose" | "listed" | "reviewed" | "reviewedToChangeTisty";

export type Reach =
  | "everything"
  | "diary"
  | { list: string }
  | { folder: string }
  | { root: "agents" }
  | { hosts: string[] }
  | { event: string }
  | { type: string };

export interface Asked {
  key: string;
  id: string;
  required: boolean;
  class: Class;
  changesTisty: boolean;
  reach: Reach;
  chosen: "list" | "folder" | null;
  within: string | null;
  /** Why it asks, in its author's own words; none on what the person already gave it. */
  why: string | null;
  /** The same by language, where its package says it. */
  whys?: Record<string, string>;
}

export interface Warning {
  class: Class;
  ids: string[];
}

export interface Card {
  kind: "card";
  print: string;
  id: string;
  name: string;
  version: string;
  description: string;
  /** What its author wrote as their own name, which nobody checked. */
  author: string;
  /** Whose it is in the signed directory, when it came from there. */
  account?: string | null;
  provenance: Provenance;
  official: boolean;
  required: Asked[];
  optional: Asked[];
  withheld: Asked[];
  warnedRequired: Warning | null;
  linked: string[];
  documents: DocumentType[];
  /** What its package says of it by language, its name and description among it. */
  locales?: Record<string, PluginLocale>;
  /** The version it takes the place of: then what it asks and says is only what is new. */
  replaces?: string | null;
}

/** A type of document the plugin declares, and what it holds agents to in documents with its mark. */
export interface DocumentType {
  kind: string;
  madeBy: "person" | "agents" | "plugin";
  agents: "write" | "add" | "nothing";
  attach: boolean;
}

export interface Refused {
  kind: "refused";
  code: string;
  about: string | null;
}

export type Looked = Card | Refused;

export type Standing = "ready" | "off" | "safe" | "disabled" | "short";

export interface Row {
  id: string;
  name: string;
  version: string;
  provenance: Provenance;
  official: boolean;
  standing: Standing;
  why: string | null;
  about: string | null;
  // Where its author keeps it, said only of one that does not open.
  repository: string | null;
  failed: boolean;
  stopped: boolean;
  /** The person turned it off, and it stays off until they turn it on. */
  turnedOff?: boolean;
  /** What its package says of it; none when the package is no longer the one approved. */
  says?: {
    description: string;
    author: string;
    /** Whose it is in the signed directory, when it came from there. */
    account?: string | null;
    icon: string | null;
    categories?: string[];
    keywords?: string[];
  } | null;
  /** Set while a version the directory withdrew waits for the person to turn it on or remove it. */
  withdrawn?: { reason: "security" | "terms"; why: string } | null;
  granted: Asked[];
  off: Asked[];
}

export interface Listed {
  community: boolean;
  // Two starts in a row failed and community plugins wait, with the name of the one then loading when it is known.
  safe: { suspect: string | null } | null;
  plugins: Row[];
}

export interface Place {
  id: string;
  name: string;
}

export interface Places {
  lists: Place[];
  folders: Place[];
}

export interface Marked {
  taken: string[];
  accepted: string[];
  within: Record<string, string>;
  /** The last warning about a plugin nobody reviewed was answered. */
  unverified: boolean;
}

export const pluginLook = (at: string): Promise<Looked> => invoke("plugin_look", { at });

export const pluginInstall = (print: string, marked: Marked): Promise<string> =>
  invoke("plugin_install", { print, marked });

/** The version looked at takes the place of the one installed, which stays whole if anything goes wrong. */
export const pluginUpdate = (print: string, marked: Marked): Promise<void> =>
  invoke("plugin_update", { print, marked });

/** A newer version in the directory of one installed from it. */
export interface Ahead {
  id: string;
  version: string;
  /** Whether it asks for more than it was given; null when only the package can tell. */
  asks: boolean | null;
}

/** Read from the directory already on this computer: it asks nothing of the network. */
export const pluginsAhead = (): Promise<Ahead[]> => invoke("plugins_ahead");

export const pluginsListed = (): Promise<Listed> => invoke("plugins_listed");

export const pluginRemove = (id: string): Promise<void> => invoke("plugin_remove", { id });

/** A plugin closed because its new version needs permissions the person never approved. */
export interface PausedUpdate {
  id: string;
  version: string;
}

export interface Kept {
  row: Row;
  paused: PausedUpdate | null;
  package: OpenPlugin | null;
}

export const pluginKept = (id: string): Promise<Kept> => invoke("plugin_kept", { id });

export const pluginConfigure = (id: string, permission?: string): Promise<void> =>
  invoke("plugin_configure", { id, permission });

export const pluginsPaused = (): Promise<PausedUpdate[]> => invoke("plugins_paused");

export const pluginTurnOff = (id: string): Promise<void> => invoke("plugin_turn_off", { id });
/** Out of the list of Settings, or back in it, for Tisty's own; what is on stays on. */

export const pluginTurnOn = (id: string): Promise<void> => invoke("plugin_turn_on", { id });

export const pluginGrant = (
  id: string,
  permission: string,
  on: boolean,
  warningRead: boolean,
  within?: string,
): Promise<void> =>
  invoke("plugin_grant", { id, permission, on, warningRead, within: within ?? null });

/** Which of the plugins that may draw the mermaid fences does; none leaves them to Tisty. */
export const pluginDrawsMermaid = (id: string | null): Promise<void> =>
  invoke("plugin_draws_mermaid", { id });

/** The person was shown the official plugins on this computer, so they are not presented again. */
export const pluginsMet = (): Promise<void> => invoke("plugins_met");

/** Turns the community plugins on or off; turned off, it answers with the ones that were open and stopped. */
export const pluginsCommunity = (on: boolean): Promise<readonly string[]> =>
  invoke("plugins_community", { on });

export const pluginPlaces = (): Promise<Places> => invoke("plugin_places");

export const pluginForget = (): Promise<void> => invoke("plugin_forget");

export interface Shelved {
  id: string;
  name: string;
  version: string;
  /** The day that version entered the directory, as `2026-12-24`; none for the ones that come with Tisty. */
  on: string | null;
  description: string | null;
  author: string;
  categories: string[];
  keywords: string[];
  /** Its words in English and as first written, that it is found by too. */
  also: string[];
  official: boolean;
  /** It installs from the copy the installer carries, with no network. */
  carried: boolean;
  permissions: { id: string; required: boolean; class: Class }[];
  installed: string | null;
  /** The name of another one here under the same id, which did not come from the directory. */
  another: string | null;
  /** Whether any version runs here: `version` is the newest that does, or the newest of all when none does. */
  opens: boolean;
  /** The newest of all, when it cannot be installed here, and why. */
  newest: { version: string; code: string; about: string | null } | null;
}

/** `unpublished`: its address answered that there is no list there yet. */
export type ShelfStanding = "ready" | "empty" | "noDirectory" | "unpublished";

export interface Shelf {
  standing: ShelfStanding;
  community: boolean;
  issued: number | null;
  entries: Shelved[];
  /** The installed ones this update paused, by name. */
  paused?: string[];
}

export const directoryOpen = (): Promise<Shelf> => invoke("directory_open");

export const directoryRefresh = (): Promise<Shelf> => invoke("directory_refresh");

export const directoryInstall = (id: string): Promise<Looked> =>
  invoke("directory_install", { id });

/** What it says of itself at length, from what this computer already keeps. */
export const directoryAbout = (id: string): Promise<string | null> =>
  invoke("directory_about", { id });

export interface Away {
  id: string;
  name: string;
}

export const pluginsAway = (): Promise<Away[]> => invoke("plugins_away");

/** One of Tisty's own, from the copy that came with this version: to install it again or answer what its new version asks. */
export const pluginLookOwn = (id: string): Promise<Looked> => invoke("plugin_look_own", { id });
