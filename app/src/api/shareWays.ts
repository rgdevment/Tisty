import { invoke } from "@tauri-apps/api/core";

export interface HeldByPlugin {
  plugin: string;
  share: string;
  link: string;
}

export interface ShareWays {
  plugins: string[];
  usual: string | null;
  withFolio: boolean;
  // No plugin may be handed this document, so only Folio is offered for it.
  keptFromPlugins: boolean;
  held: HeldByPlugin | null;
}

export interface StaysHere {
  pictures: number;
  files: number;
  pages: number;
  languages: number;
}

export interface ShareParcel {
  plugin: string;
  hosts: string[];
  doc: string;
  title: string;
  text: string;
  share: string | null;
  stays: StaysHere;
  secrets: { named: string; under: string | null }[];
}

export const shareWays = (id: string): Promise<ShareWays> => invoke("doc_share_ways", { id });

// Without a plugin it is Folio, the way Tisty shares unless told otherwise.
export const shareWayChosen = (plugin: string | null): Promise<void> =>
  invoke("share_way_chosen", { plugin });

export const shareParcel = (id: string): Promise<ShareParcel> => invoke("doc_share_parcel", { id });

export const sharedByPlugin = (id: string, back: HeldByPlugin): Promise<string> =>
  invoke("doc_shared_by_plugin", { id, ...back });

export const shareLetGo = (id: string): Promise<void> => invoke("doc_share_let_go", { id });
