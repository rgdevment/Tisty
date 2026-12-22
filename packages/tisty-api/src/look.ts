import type { LookChangedArgs, UiCopyArgs, UiOpenArgs } from "./args";
import type { Theme } from "./shapes";

export type ThemeToken = keyof Theme;
export type Look = LookChangedArgs;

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
}

export type OpenAsked = UiOpenArgs;

// The tisty:// link of a task or a document the plugin reads, copied for the person.
export type CopyAsked = UiCopyArgs;
