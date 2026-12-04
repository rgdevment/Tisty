/** The keys held while another is pressed. */
export type Held = { readonly ctrlKey: boolean; readonly metaKey: boolean };

/** How the keyboard commands Tisty on one system. */
export interface Keys {
  /** Whether the system's command key is held: ⌘ on a Mac, Ctrl elsewhere. */
  readonly modKey: (event: Held) => boolean;
  /** A shortcut as the system writes it: ⌘K on a Mac, Ctrl+K elsewhere. */
  readonly shortcut: (key: string) => string;
}

/** What the window does differently on each system; one folder per system fulfils it. */
export interface Platform {
  readonly name: "macos" | "windows" | "linux";
  readonly keys: Keys;
}
