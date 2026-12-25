import type { ThemeToken } from "./look";
// What a plugin adds to the window, as its manifest declares it and Tisty checked it.
// Where an option goes: the menu of a document, a task, a folder or a list, or that of the plugin's own entry in the
// sidebar. It goes last there, under the plugin's name, and only where the plugin may read what the menu opened on.
// "block" is the header of the window of its blocks, which Tisty draws: up to three buttons, the last one the main one.
export type BarPlace = "doc" | "task" | "folder" | "list" | "view" | "block";

// What must hold for an option to show; Tisty judges it and the plugin is not asked. `kinds` are "doc", "diary", "ideas"
// or the plugin's own, and with `locked` goes only on a document. `archived` goes on a document, a folder or a list.
// A locked or archived document is read only with docs.locked, and a private one, as the diary is at first, only with
// docs.private: without it, an option for them never shows.
export interface BarWhen {
  readonly kinds?: readonly string[];
  readonly locked?: boolean;
  readonly archived?: boolean;
}

export interface PluginCommand {
  readonly id: string;
  readonly title: string;
}

// Who draws the header of a view: Tisty, with its title and the name of the plugin, or its own page. With "own" Tisty
// keeps only the strip on top that moves the window, 44 px high, and says at its right end which plugin shows the view,
// unless it is one of Tisty's own.
export type ViewHeader = "tisty" | "own";

// What stands over a view while it opens. "tisty" is what any view has: Tisty's own wait, seen only past 300 ms and until
// the page has read what it asked for. With "own" the page paints its own from the start. With "until-asked" Tisty covers
// the view from the start until its page has asked for all of `ahead`, so it paints itself first and then asks.
export type ViewOpening = "tisty" | "own" | "until-asked";

// The reads a view may have made ahead: none needs an id the manifest cannot know.
export type AheadMethod =
  | "tasks.list"
  | "tasks.listLists"
  | "docs.list"
  | "docs.listFolders"
  | "links.getNetwork"
  | "store.get"
  | "store.list"
  | "settings.get"
  | "sync.check"
  | "agents.check"
  | "agents.list"
  | "agents.getWaiting"
  | "agents.getMeters";

// A read Tisty makes while the page still loads. The page asks for it as for any other, with the same arguments, and gets
// that answer. It is made only while the person allows its permission, and let go when the page has not asked within 10 s.
export interface PluginAhead {
  readonly method: AheadMethod;
  // Left out when it takes none. Tisty adds `near` to `links.getNetwork` when it told the page one.
  readonly args?: Readonly<Record<string, unknown>>;
}

export interface PluginView {
  readonly id: string;
  readonly title: string;
  readonly icon: string;
  readonly entry: string;
  // Left out, "tisty".
  readonly header?: ViewHeader;
  // Up to three, each method once.
  readonly ahead?: readonly PluginAhead[];
  // Left out, "tisty". "until-asked" needs `ahead`.
  readonly opening?: ViewOpening;
}

export interface PluginBarItem {
  readonly id: string;
  // In "block", `{document}` stands for the name of the document: Tisty writes it, and the plugin is never told. The
  // button that names it is the one that saves, and Ctrl+S or ⌘S runs it while the keys are out of the page.
  readonly title: string;
  readonly where: BarPlace;
  // One of `commands`, told to the main page. In "block" it is not declared there: only the page of that window is told.
  // Left out, only in "block", the title is no button but words under the name of the window, shown while they are active.
  readonly command?: string;
  // Only in "block": the button opens a menu, drawn by the page of the window at its top edge, `left` pixels in. The page
  // answers the command when the menu closes, with `{ back: true }` for the keys to go back to the button.
  // It hears the keys on its whole window: on a Mac a page cannot give a row the focus before the person touches it.
  readonly menu?: boolean;
  // One of the icons a view takes; without it, a puzzle piece.
  readonly icon?: string;
  readonly when?: BarWhen;
  // Why it cannot be chosen, said while the plugin has it disabled with `ui.setItems`.
  readonly reason?: string;
}

export interface PluginBlock {
  // The fence it goes in: the plugin's id, a colon and a name. Tisty's own `mermaid` goes to one Tisty reviewed.
  readonly language: string;
  readonly title: string;
  readonly entry: string;
  // A page of its own where the block is worked on at length and written back to its fence.
  readonly window?: string;
  readonly picture?: string;
  readonly starter?: string;
}

export interface PluginChoice {
  readonly id: string;
  readonly title: string;
}

// The person's choices, drawn by Tisty in Settings, Plugins under settings.own; a folder or a list is one of
// Tisty's, by its id, and only a list the plugin reads or writes tasks in. A secret is kept by the system and never told to
// the plugin, which names it in `network.fetch` for Tisty to send in a header, and only to `host`, one of its approved hosts.
export type PluginSetting = {
  readonly id: string;
  readonly title: string;
  readonly hint?: string;
} & (
  | { readonly kind: "toggle"; readonly default: boolean }
  | { readonly kind: "choice"; readonly options: readonly PluginChoice[]; readonly default: string }
  | { readonly kind: "text"; readonly default: string }
  | {
      readonly kind: "number";
      readonly min: number;
      readonly max: number;
      readonly step: number;
      readonly default: number;
    }
  | { readonly kind: "folder" }
  | { readonly kind: "list" }
  | { readonly kind: "secret"; readonly host: string }
);

// A mode of the quick capture, beside Tisty's own, under ui.capture. The window, its keys and the field are Tisty's:
// the plugin hears nothing until the person keeps the words, and then only those kept in its own mode, sent to its main
// page as a `capture.keep` call. `to` tells the person where they go. `most` holds them to that many characters.
export interface PluginCapture {
  readonly id: string;
  readonly title: string;
  readonly icon: string;
  readonly hint: string;
  readonly to: string;
  readonly most?: number;
}

// The page that shows the documents of a type: one the plugin declares, under ui.sheets, or one it does not, under the
// risky ui.sheets-others. Each kind is asked for by a permission of its own. With
// "own" the page draws the document; with "days", for a type written by days, Tisty draws them and the page sits above
// them and says its height with `sheet.resize`. Tisty always draws who shows it and a way out to the document as any other,
// and opens it so when the plugin may not read it, or write it where the type is not its own.
// `menu` names up to 3 of the plugin's commands for the entry the type has in the sidebar.
export interface PluginSheet {
  readonly kind: string;
  readonly entry: string;
  readonly layout: "own" | "days";
  readonly menu?: readonly string[];
}

export interface PluginStart {
  readonly id: string;
  readonly title: string;
  readonly source: string;
}

export interface PluginCreate {
  readonly id: string;
  readonly title: string;
  readonly language: string;
  // The icon and the hue are Tisty's own; the contract lists them as folderIcons and folderHues.
  readonly folder?: { readonly title: string; readonly icon?: string; readonly hue?: string };
  readonly starts: readonly PluginStart[];
}

// The rows of a folder of Tisty's own in the sidebar, under ui.trees. Tisty draws them as its own; the plugin says which go
// with `tree.show`, naming what is declared here, so every word that may appear there comes with the package. In a note,
// `{name}` stands for the name of an agent or a skill, said with the row. An action runs one of the plugin's commands,
// which asks for ui.commands too. They are drawn while yours is the plugin the person chose to show the folder.
export interface PluginTree {
  readonly id: string;
  readonly root: "agents";
  readonly sections?: readonly PluginChoice[];
  readonly states?: readonly PluginTreeState[];
  readonly notes?: readonly PluginChoice[];
  readonly actions?: readonly PluginTreeAction[];
}

// The dot of a document: green, hollow amber, amber, red or hollow gray.
export type PluginTone = "ok" | "warns" | "waits" | "failed" | "off";

export interface PluginTreeState extends PluginChoice {
  readonly tone: PluginTone;
}

export interface PluginTreeAction extends PluginChoice {
  readonly command: string;
}

// The reads a card may have made ahead, of the document it is of.
export type CardAheadMethod = "docs.get" | "links.getCard" | "agents.get";

// As `PluginAhead`, but its arguments are never said: Tisty gives the `id` of the document. Let go after 1 s.
export interface PluginCardAhead {
  readonly method: CardAheadMethod;
}

// A card over the text of each document in a folder Tisty itself knows, under ui.cards, for a plugin that reads that folder.
// Tisty always draws above it what the document is, whose, how it stands and all the person approves, and under the text its
// own buttons. The rest is the card of the one plugin the person chose to show the folder, under its name.
export interface PluginCard {
  readonly id: string;
  readonly title: string;
  readonly root: "agents";
  readonly entry: string;
  // Up to three, each method once.
  readonly ahead?: readonly PluginCardAhead[];
}

export interface PluginSettingWords {
  readonly title?: string;
  readonly hint?: string;
  readonly options?: Readonly<Record<string, string>>;
}

export interface PluginCaptureWords {
  readonly title?: string;
  readonly hint?: string;
  readonly to?: string;
}

export interface PluginCreateWords {
  readonly title?: string;
  readonly folder?: string;
  readonly starts?: Readonly<Record<string, string>>;
}

export interface PluginTreeWords {
  readonly sections?: Readonly<Record<string, string>>;
  readonly states?: Readonly<Record<string, string>>;
  readonly notes?: Readonly<Record<string, string>>;
  readonly actions?: Readonly<Record<string, string>>;
}

// What Tisty shows of a plugin in one language, from the package's `locales/<language>.json`.
export interface PluginLocale {
  readonly name?: string;
  readonly description?: string;
  // In place of the manifest's, under the same rules.
  readonly keywords?: readonly string[];
  readonly about?: string;
  // Why it asks for each permission, by its id. One asked for twice adds what narrows it, as in "events.hear event:tasks".
  readonly permissions?: Readonly<Record<string, string>>;
  readonly commands?: Readonly<Record<string, string>>;
  readonly views?: Readonly<Record<string, string>>;
  readonly bars?: Readonly<Record<string, string>>;
  // Why an option is disabled, by the id of the option.
  readonly reasons?: Readonly<Record<string, string>>;
  // Keyed by the block's language, which is how a block is named.
  readonly blocks?: Readonly<Record<string, string>>;
  readonly settings?: Readonly<Record<string, PluginSettingWords>>;
  readonly captures?: Readonly<Record<string, PluginCaptureWords>>;
  readonly create?: Readonly<Record<string, PluginCreateWords>>;
  readonly trees?: Readonly<Record<string, PluginTreeWords>>;
  readonly cards?: Readonly<Record<string, string>>;
  // Keyed by the kind of a type of document the manifest declares. Settings shows it over the kind, never instead of it.
  readonly documents?: Readonly<Record<string, string>>;
}

export interface PluginTheme {
  readonly light: Readonly<Partial<Record<ThemeToken, string>>>;
  readonly dark: Readonly<Partial<Record<ThemeToken, string>>>;
}
