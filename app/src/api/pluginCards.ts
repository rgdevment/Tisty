import { invoke } from "@tauri-apps/api/core";

export interface MountedCard {
  readonly plugin: string;
  readonly card: string;
  readonly entry: string;
  /** Any other is signed with the name of its plugin. */
  readonly official: boolean;
}

export const pluginCard = (file: string): Promise<MountedCard | null> =>
  invoke("plugin_card", { file });

/** The one of these places of a document that the plugin names, as it was told of it. */
export const pluginCardPlace = (at: string, among: readonly string[]): Promise<string | null> =>
  invoke("plugin_card_place", { at, among });
