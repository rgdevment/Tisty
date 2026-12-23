import type {
  CardChangedArgs,
  LookChangedArgs,
  SheetChangedArgs,
  UiCopyArgs,
  UiOpenArgs,
} from "./args";
import type { Theme } from "./shapes";

export type ThemeToken = keyof Theme;
export type Look = LookChangedArgs;

export type SheetTold = SheetChangedArgs;
export type CardTold = CardChangedArgs;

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
  readonly sheet?: SheetTold;
  // Only in a page declared as a card.
  readonly card?: CardTold;
}

export type OpenAsked = UiOpenArgs;

export type CopyAsked = UiCopyArgs;
