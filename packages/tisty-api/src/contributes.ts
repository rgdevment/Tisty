import type { ThemeToken } from "./look";
// What a plugin adds to the window, as its manifest declares it and Tisty checked it.
// Where an option goes: the menu of a document, a task, a folder or a list, or that of the plugin's own entry in the
// sidebar. It goes last there, under the plugin's name, and only where the plugin may read what the menu opened on.
// "block" is the header of the window of its blocks, which Tisty draws: up to three buttons, the last one the main one.
export type BarPlace = "doc" | "tasks" | "folder" | "list" | "view" | "block";

// What must hold for an option to show; Tisty judges it and the plugin is not asked. `types` are "doc", "diary", "ideas"
// or the plugin's own, and with `locked` goes only on a document. `archived` goes on a document, a folder or a list.
// A locked or archived document is read only with docs.locked, and a private one, as the diary is at first, only with
// docs.private: without it, an option for them never shows.
export interface BarWhen {
  readonly types?: readonly string[];
  readonly locked?: boolean;
  readonly archived?: boolean;
}

export interface PluginCommand {
  readonly id: string;
  readonly title: string;
}

export interface PluginView {
  readonly id: string;
  readonly title: string;
  readonly icon: string;
  readonly entry: string;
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

// The person's choices, drawn by Tisty in Settings, Plugins under settings.own; a folder is one of Tisty's, by its id.
export type PluginSetting = {
  readonly id: string;
  readonly title: string;
  readonly hint?: string;
} & (
  | { readonly type: "toggle"; readonly default: boolean }
  | { readonly type: "choice"; readonly options: readonly PluginChoice[]; readonly default: string }
  | { readonly type: "text"; readonly default: string }
  | {
      readonly type: "number";
      readonly min: number;
      readonly max: number;
      readonly step: number;
      readonly default: number;
    }
  | { readonly type: "folder" }
);

// A mode of the quick capture, beside Tisty's own, under ui.capture. The window, its keys and the field are Tisty's:
// the plugin hears nothing until the person keeps the words, and then only those kept in its own mode, sent to its main
// page as a `capture` call. `to` tells the person where they go. `most` holds them to that many characters.
export interface PluginCapture {
  readonly id: string;
  readonly title: string;
  readonly icon: string;
  readonly hint: string;
  readonly to: string;
  readonly most?: number;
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
  readonly folder?: { readonly title: string; readonly icon?: string; readonly hue?: string };
  readonly starts: readonly PluginStart[];
}

export type SettingValue = boolean | string | number | null;

export interface Contributes {
  readonly commands: readonly PluginCommand[];
  readonly views: readonly PluginView[];
  readonly bars: readonly PluginBarItem[];
  readonly blocks: readonly PluginBlock[];
  readonly settings?: readonly PluginSetting[];
  readonly captures?: readonly PluginCapture[];
  readonly create?: readonly PluginCreate[];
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

// What Tisty shows of a plugin in one language, from the package's `locales/<language>.json`.
export interface PluginLocale {
  readonly name?: string;
  readonly description?: string;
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
  // Keyed by the kind of a type of document the manifest declares. Settings shows it over the kind, never instead of it.
  readonly documents?: Readonly<Record<string, string>>;
}

export interface OpenPlugin {
  readonly id: string;
  // The mark of the installed package: with another one, its frames start again.
  readonly print?: string;
  readonly name: string;
  readonly contributes: Contributes;
  readonly granted: readonly string[];
  // What it asks for that the person left off and can turn on in Settings.
  readonly off?: readonly string[];
  // By language; the window falls back to "en", then to `name` and the manifest's titles.
  readonly locales?: Readonly<Record<string, PluginLocale>>;
  // It may draw the `mermaid` and `mmd` fences. Only the one the person has draw them carries those blocks.
  readonly drawsMermaid?: boolean;
  // The kinds of event the person let it hear; its frames are told of each, with no answer expected.
  readonly hears?: readonly string[];
  // Its colours, checked by Tisty: by mode, each token to its #hex. A mode it leaves out stays Tisty's.
  readonly theme?: PluginTheme;
}

export interface PluginTheme {
  readonly light: Readonly<Partial<Record<ThemeToken, string>>>;
  readonly dark: Readonly<Partial<Record<ThemeToken, string>>>;
}

// What the window sends a plugin's main page when the person runs one of its commands. The document, task, folder or list
// it was run on comes only when the plugin may read it, and `view` when it was run on its own entry in the sidebar.
export interface CommandAsked {
  readonly command: string;
  readonly doc?: string;
  readonly task?: string;
  readonly folder?: string;
  readonly list?: string;
  readonly view?: string;
  readonly left?: number;
}

// What Tisty sends a plugin's main page as `capture` when the person keeps words in one of its modes. To answer is to say
// they are kept, so answer once they are written. An error, a refusal or no answer leaves them in the capture, and the
// person may send them again: the same words can arrive twice, never be lost. With no commands, that page opens when the
// person chooses the mode and closes a minute after the last answer, so what is not written by then is lost.
export interface CaptureAsked {
  readonly mode: string;
  readonly text: string;
}

// `refused` is why they were not kept, on one line of up to 200 characters, shown under the plugin's name.
export type CaptureAnswer = null | { readonly refused: string };
