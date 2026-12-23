import { invoke } from "@tauri-apps/api/core";

export interface MountedCard {
  readonly plugin: string;
  readonly card: string;
  readonly entry: string;
  /** Only the card of an official takes the place of what Tisty itself draws there. */
  readonly official: boolean;
}

export const pluginCard = (file: string): Promise<MountedCard | null> =>
  invoke("plugin_card", { file });
