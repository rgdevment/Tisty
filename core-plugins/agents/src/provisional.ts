// Agreed with Tisty and still on their way into tisty-api: only this file changes with them.
export interface CardTold {
  readonly doc: string;
  readonly locked: boolean;
  readonly editing: boolean;
  readonly rowsAbove: boolean;
}

export const CARD_CHANGED = "card.changed";
export const CARD_RESIZE = "card.resize";
export const CARD_OPEN_MENU = "card.openMenu";

export interface TreeAdd {
  readonly action: string;
  readonly choices?: readonly { readonly name: string; readonly value: string }[];
}

export type TreeRow =
  | { readonly section: string; readonly add?: TreeAdd; readonly rows: readonly TreeRow[] }
  | { readonly folder: string; readonly rows: readonly TreeRow[] }
  | { readonly name: string; readonly rows: readonly TreeRow[] }
  | {
      readonly doc: string;
      readonly state?: string;
      readonly note?: { readonly id: string; readonly name?: string };
    }
  | { readonly tisty: "skill-readers" | "skills-short" | "skills-unused" | "tisty-own" };

export const TREE_SHOW = "tree.show";

export interface CommandRun {
  readonly command: string;
  readonly choice?: string | null;
}
