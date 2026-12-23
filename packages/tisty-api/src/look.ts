import type { CardChangedArgs, LookChangedArgs, SheetChangedArgs } from "./args";
import type { Theme } from "./shapes";

export type ThemeToken = keyof Theme;
export type Look = LookChangedArgs;

export type PageKind =
  | "main"
  | "view"
  | "block"
  | "block-window"
  | "block-picture"
  | "sheet"
  | "card";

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
  readonly sheet?: SheetChangedArgs;
  // Only in a page declared as a card.
  readonly card?: CardChangedArgs;
}
