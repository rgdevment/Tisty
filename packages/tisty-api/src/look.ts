import type { UiOpenArgs } from "./contract";

// The window's colors and language, handed to every plugin frame so it can look like Tisty.
export type ThemeToken =
  | "bg"
  | "panel"
  | "rail"
  | "desk"
  | "sheet"
  | "ink"
  | "soft"
  | "faint"
  | "accent"
  | "line"
  | "hair"
  | "hover"
  | "active"
  | "accent-soft";

// The colours a folder or a list can wear, and the one Agents keep for their own.
export type HueToken =
  | "red"
  | "orange"
  | "amber"
  | "green"
  | "teal"
  | "blue"
  | "indigo"
  | "purple"
  | "pink"
  | "brown"
  | "gray"
  | "coral";

export interface Look {
  readonly theme: Readonly<Record<ThemeToken, string>>;
  readonly hues: Readonly<Record<HueToken, string>>;
  readonly urgent: string;
  readonly lift: string;
  readonly dark: boolean;
  readonly language: string;
}

// The document a sheet shows. Tisty sends it again as `sheet.changed` when any of it changes or the document says something else:
// read it then with docs.read. `book` is the title of the document it is a page of.
export interface SheetTold {
  // Null for a day the person closed: Tisty shows it under the page, which only takes today's words.
  readonly doc: string | null;
  readonly title: string | null;
  readonly book: string | null;
  readonly today: string;
  // With "days", whether today takes an entry, whatever page is on the screen.
  readonly writable: boolean;
}
export type PageKind = "main" | "view" | "block" | "block-window" | "block-picture" | "sheet";

export interface Hello {
  readonly tisty: number;
  readonly kind: "hello";
  readonly api: string;
  readonly page: PageKind;
  readonly permissions: readonly string[];
  readonly look: Look;
  // The task, document or tag a view was opened to show, as links.* names it.
  readonly near?: string;
  // Only in a page declared as a sheet.
  readonly sheet?: SheetTold;
}

export type OpenAsked = UiOpenArgs;

// The tisty:// link of a task or a document the plugin reads, copied for the person.
export type CopyAsked =
  | { readonly task: string; readonly doc?: never }
  | { readonly doc: string; readonly task?: never };
