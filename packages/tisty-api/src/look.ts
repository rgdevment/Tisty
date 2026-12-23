import type { CardChangedArgs, LookChangedArgs, UiCopyArgs, UiOpenArgs } from "./args";
import type { Theme } from "./shapes";

export type ThemeToken = keyof Theme;
export type Look = LookChangedArgs;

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
// The document a card is over. It comes again as `card.changed`.
export type CardTold = CardChangedArgs;

export type PageKind = "main" | "view" | "block" | "block-window" | "block-picture" | "sheet" | "card";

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
  // Only in a page declared as a card.
  readonly card?: CardTold;
}

export type OpenAsked = UiOpenArgs;

// The tisty:// link of a task or a document the plugin reads, copied for the person.
export type CopyAsked = UiCopyArgs;
