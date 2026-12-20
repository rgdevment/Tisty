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

export interface Hello {
  readonly tisty: number;
  readonly kind: "hello";
  readonly look: Look;
  // The task, document or tag a view was opened to show, as links.* names it.
  readonly near?: string;
}

// A doc by its docs.list id, or by the id links.* give a doc or a page node; a tag by its name, without the #;
// a file by its links.* id, in its own app or, with `folder`, in the folder that holds it.
export type OpenAsked =
  | { readonly task: string; readonly doc?: never; readonly tag?: never; readonly file?: never }
  | { readonly doc: string; readonly task?: never; readonly tag?: never; readonly file?: never }
  | { readonly tag: string; readonly task?: never; readonly doc?: never; readonly file?: never }
  | {
      readonly file: string;
      readonly folder?: boolean;
      readonly task?: never;
      readonly doc?: never;
      readonly tag?: never;
    };

// The tisty:// link of a task or a document the plugin reads, copied for the person.
export type CopyAsked =
  | { readonly task: string; readonly doc?: never }
  | { readonly doc: string; readonly task?: never };
