import type {
  PluginBarItem,
  PluginBlock,
  PluginCapture,
  PluginCard,
  PluginCommand,
  PluginCreate,
  PluginSetting,
  PluginSheet,
  PluginTheme,
  PluginTree,
  PluginView,
} from "./contributes";

// The licences a plugin and each library it bundles may be under, as SPDX writes them.
export type PluginLicense =
  | `${"MIT" | "ISC" | "BSD-2-Clause" | "BSD-3-Clause"}${"" | " AND LicenseRef-ART-1.0"}`
  | "Apache-2.0"
  | "MPL-2.0"
  | `${"LGPL" | "GPL" | "AGPL"}-3.0${"" | "-only" | "-or-later"}`;

export type PluginPlatform = "windows" | "macos" | "linux";

export interface PluginPermission {
  readonly id: string;
  // `docs.locked`, `notices.show` and `agents.sessions` can only be asked for as optional.
  readonly required: boolean;
  // Why the plugin needs it, in up to 200 characters.
  readonly why: string;
  // The name of a list to suggest: the person picks the real one.
  readonly list?: string;
  // The name of a folder to suggest: the person picks the real one.
  readonly folder?: string;
  // A folder Tisty itself knows, in place of `folder` and with nothing to pick: "agents" is the AGENTS folder, on
  // every computer, and never another one someone gives that name.
  readonly root?: "agents";
  // With `network.fetch`, the hosts it asks for, as "api.example.com": no scheme, port or path.
  readonly hosts?: readonly string[];
  readonly event?: "tasks" | "docs" | "links" | "sync";
  // The one type of document it is for, needed there: one of its own, `id/name`, for `ui.sheets`; any other, `diary`
  // included, for `ui.sheets-others`; and any for `docs.private`.
  // `diary` with `docs.write` writes in the diary, and in nothing else.
  readonly kind?: string;
}

// A production library the package carries: each one in its lockfile, never a devDependency.
export interface BundledLibrary {
  readonly name: string;
  readonly version: string;
  readonly license: PluginLicense;
  // Changed by the plugin's own build. Only then may it be one Tisty lends this plugin, which is otherwise declared in `uses`.
  readonly modified?: boolean;
}

// A type of document of the plugin's own. The person decides over its `policy`, which rules nothing until they do.
export interface PluginDocument {
  // The id of the plugin, a slash and a name.
  readonly kind: string;
  // What Settings calls it.
  readonly title?: string;
  // The line that marks a document of this type: `kind`, with that same kind.
  readonly marker: { readonly field: "kind"; readonly value: string };
  // Whose hand makes the first one.
  readonly madeBy: "person" | "agents" | "plugin";
  readonly write: {
    // What an assistant may do in one: write as it likes, or nothing.
    readonly mode: "free" | "none";
    // Whether an assistant may change the words already there. "no" when nothing is written.
    readonly rewrite: "yes" | "no";
    readonly attach: boolean;
  };
  readonly policy?: {
    readonly agents?: "closed" | "ask" | "open";
    readonly share?: "never" | "yes";
    // Whether plugins see them. "own" is for the one that declares the type
    // and those given docs.private for it, and "hidden" for none, not even it.
    readonly plugins?: "hidden" | "own" | "visible";
    // What counts them; each once.
    readonly indices?: readonly ("brain" | "alike" | "review" | "forgotten")[];
    readonly notes?: boolean;
  };
}

// The `manifest.json` of a plugin. One that leaves out a field without a `?` is refused, and so is a field not here.
// The package it comes in is at most 2 MB zipped; a shared library is not in it, so it never counts.
export interface PluginManifest {
  readonly id: string;
  readonly name: string;
  readonly version: string;
  readonly description: string;
  // What it is filed under in Community: one or two of those `categories` lists in `sdk/rules.json`. Tisty passes over
  // one it does not know.
  readonly categories?: readonly string[];
  // The words it is found by: up to 8, of up to 30 characters each.
  readonly keywords?: readonly string[];
  // What it does, at length: up to 1000 characters of plain text, where "\n" breaks a line.
  readonly about?: string;
  readonly author: { readonly name: string; readonly url: string };
  readonly repository: string;
  readonly license: PluginLicense;
  // The first Tisty it runs on, as ">=1.61.0". It never says a last one: every later Tisty with the same major number runs it.
  readonly tisty: string;
  readonly api: string;
  readonly platforms: readonly PluginPlatform[];
  readonly permissions: readonly PluginPermission[];
  readonly contributes: {
    readonly commands?: readonly PluginCommand[];
    readonly views?: readonly PluginView[];
    readonly bars?: readonly PluginBarItem[];
    readonly blocks?: readonly PluginBlock[];
    readonly settings?: readonly PluginSetting[];
    readonly captures?: readonly PluginCapture[];
    readonly sheets?: readonly PluginSheet[];
    readonly create?: readonly PluginCreate[];
    readonly trees?: readonly PluginTree[];
    readonly cards?: readonly PluginCard[];
  };
  // Libraries Tisty lends, as "name@major": `mermaid@12`, and only to a plugin that draws the `mermaid` blocks. Any other
  // carries its own copy, in `bundles`. Its frames load each from `@uses/<name@major>/` beside its own files.
  readonly uses?: readonly string[];
  // What it carries beyond those, which asks for the `libraries.bundled` permission as required.
  readonly bundles?: readonly BundledLibrary[];
  // The files outside Tisty it may ask for: a base, `{home}`, `{wsl}` or one of `{env:CLAUDE_CONFIG_DIR}`, `{env:CODEX_HOME}`,
  // `{env:COPILOT_HOME}`, `{env:DSH_HOME}`, `{env:DSH_AGENTS_HOME}` and `{env:GEMINI_CLI_HOME}`, and then names with `/`.
  // `*` stands for one name and a last `**` for all below, as in `{home}/.claude/skills/**`: only after two names from
  // `{home}`, `{wsl}` or `{env:GEMINI_CLI_HOME}`, or one from the rest. None reaches a file that runs or holds a key.
  readonly linked?: readonly string[];
  // Tisty opens `index.html`, the page out of sight, for a command or an event it hears, and closes it a minute after its
  // last call. One that hears, or has `trees`, opens too with Tisty, and for another language, permission or setting.
  // What it holds only in memory is lost: a timer, a draft it did not save. It never closes with a call unanswered.
  // One with `views` and no commands or `trees` hears only in the view the person has open: to hear with none, say `awake`.
  // With `awake` it opens with Tisty and stays open, and with `share.provider` it always does.
  readonly awake?: boolean;
  readonly theme?: Partial<PluginTheme>;
  // The types of document it declares, which Tisty checks field by field.
  readonly documents?: readonly PluginDocument[];
}
