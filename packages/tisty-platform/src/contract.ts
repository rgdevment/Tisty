/** The keys held while another is pressed. */
export type Held = { readonly ctrlKey: boolean; readonly metaKey: boolean };

/** Every modifier held while a key is pressed. */
export type Moving = Held & { readonly altKey: boolean; readonly shiftKey: boolean };

/** A key pressed, with what was held and whether a word is being composed. */
export type Pressed = Moving & {
  readonly key: string;
  readonly code: string;
  readonly isComposing: boolean;
};

/** A press of a mouse button. */
export type Clicked = { readonly button: number; readonly ctrlKey: boolean };

/** How far a caret walk goes. */
export type Walk = "line" | "letter" | "start" | "end";

/** A caret sent to an edge of its line: toward its start or its end, as seen or as written. */
export type Edge = { readonly toStart: boolean; readonly visual: boolean };

/** Home or End on its own line, and whether it reaches with Shift. */
export type LineKey = { readonly toStart: boolean; readonly reaching: boolean };

/** How the keyboard commands Tisty on one system. */
export interface Keys {
  /** Whether the system's command key is held: ⌘ on a Mac, Ctrl elsewhere. */
  readonly modKey: (event: Held) => boolean;
  /** A shortcut as the system writes it: ⌘K on a Mac, Ctrl+K elsewhere. */
  readonly shortcut: (key: string) => string;
  /** A shortcut with Shift too: ⇧⌘P on a Mac, Ctrl+Shift+P elsewhere. */
  readonly shiftedShortcut: (key: string) => string;
  /** The command key's own label, set before keys with a space: ⌘ or Ctrl. */
  readonly command: string;
  /** The Option key's own label: ⌥ or Alt. */
  readonly option: string;
  /** The command key as `aria-keyshortcuts` names it: Meta or Control. */
  readonly commandAria: string;
  /** The keys that paste without format, after the command key. */
  readonly pastePlain: string;
  /** The keys held to move a row up or down, as a label and as `aria-keyshortcuts`. */
  readonly moveKeys: string;
  readonly moveShortcuts: string;
  /** Whether the keys held move a row. */
  readonly moveKey: (event: Moving) => boolean;
  /** Whether a click asks for the menu of what is under it. */
  readonly menuClick: (event: Clicked) => boolean;
  /** Whether a click that asks for the menu also chooses the word under it, so the caret is put back. */
  readonly menuChoosesWord: boolean;
  /** Whether a key asks to delete what is chosen. */
  readonly deletes: (event: Held & { readonly key: string }) => boolean;
  /** Letters whose own meaning in a field the system would act on, so the page stops it. */
  readonly hushedInFields: readonly string[];
  /** The walk a held Control and a letter ask for, as a Mac's text fields walk. */
  readonly caretWalk: (event: Moving, letter: string) => Walk | null;
  /** The edge of the line the command key and an arrow ask for, beyond the walks. */
  readonly commandEdge: (event: Pressed) => Edge | null;
  /** What Home or End alone does on its line, where the system gives them one. */
  readonly lineKey: (event: Pressed) => LineKey | null;
  /** The end of the page a key asks for, with the command key and Shift already held. */
  readonly pageEdge: (event: Pressed) => "start" | "end" | null;
}

/** How the window draws its own frame on one system. */
export interface Chrome {
  /** The window's own buttons: a Mac's three lights at the top left, or minimise, maximise and close at the top right. */
  readonly buttons: "lights" | "caption";
  /** Whether the buttons fade while the window is away, as a Mac's lights do. */
  readonly dimsWhenAway: boolean;
  /** Whether a double click where the window drags grows it, which the frameless window does not do on its own. */
  readonly doubleClickGrows: boolean;
  /** How wide the folded side rail is, in pixels, so the buttons above it fit. */
  readonly rail: number;
  /** Whether even a thin scrollbar keeps its arrows, so the viewer draws its own. */
  readonly scrollArrows: boolean;
}

/** Which key of the window's languages says each thing that is said differently on each system. */
export interface Words {
  /** Hiding the window on closing: to the menu bar on a Mac, to the tray elsewhere. */
  readonly closingHide: "closingHideBar" | "closingHide";
  /** Where to let urgent notices through the system's quiet hours. */
  readonly noticeUrgent: "noticeUrgentMac" | "noticeUrgentWindows";
}

/** What the window can do on one system, or how it does it. */
export interface Abilities {
  /** Whether the window draws HEIC itself until Tisty says otherwise. */
  readonly heicDrawn: boolean;
  /** Whether the sheet pastes by asking for the keys rather than by its own menu. */
  readonly pasteByKeys: boolean;
  /** Whether a page is typed natively unless the person turns it off. */
  readonly nativeTyping: boolean;
  /** Whether the Apple calendar is there to be opened. */
  readonly appleCalendar: boolean;
  /** The extension of a new hook's script. */
  readonly hookExt: "ps1" | "sh";
  /** Whether a dropped file's place arrives already in CSS pixels. */
  readonly dropInCss: boolean;
  /** How many times, at least, a click on a button asks a plugin's frame whether it took its last keys before going ahead of them. */
  readonly clickAsksFrame: 1 | 2;
  /** Whether a click gives the focus to the button it is on, or leaves it on nothing. */
  readonly clickFocusesButton: boolean;
  /** Where the system lists the apps that open with it, if the window can take the person there. */
  readonly startupSettings: string | null;
  /** Where the window's engine serves a scheme of Tisty's own; at a place nothing else shares, when named one and the engine has them. */
  readonly schemeOrigin: (scheme: string, place?: string) => string;
}

/** What the window does differently on each system; one folder per system fulfils it. */
export interface Platform {
  readonly name: "macos" | "windows" | "linux";
  readonly keys: Keys;
  readonly chrome: Chrome;
  readonly words: Words;
  readonly abilities: Abilities;
}
