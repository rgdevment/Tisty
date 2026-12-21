import { invoke } from "@tauri-apps/api/core";

export const INDICES = ["brain", "alike", "review", "forgotten"] as const;
export type Index = (typeof INDICES)[number];

/** What rules the documents of a type, whole. */
export interface Rules {
  agents: "closed" | "ask" | "open";
  share: "never" | "yes";
  plugins: "hidden" | "own" | "visible";
  indices: Index[];
  notes: boolean;
}

export interface TypeRow {
  kind: string;
  /** What its plugin calls it in the manifest; by language in `titles`. Never in the log. */
  title: string | null;
  titles: Record<string, string>;
  /** None while nobody here declares it: its plugin is off, stopped, changed, removed or never was. */
  plugin: string | null;
  proposed: Partial<Rules> | null;
  decided: boolean;
  rules: Rules;
}

export interface DocumentTypes {
  types: TypeRow[];
  from: string | null;
  behind: string[];
}

export const documentTypes = (): Promise<DocumentTypes> => invoke("document_types");

export const documentTypeDecide = (kind: string, decided: Rules): Promise<DocumentTypes> =>
  invoke("document_type_decide", { kind, decided });
