import { invoke } from "@tauri-apps/api/core";

// Each resolves once it is on disk, so a start that never finishes leaves the name of what it was loading.
export const pluginLoading = (id: string): Promise<void> => invoke("plugin_loading", { id });

export const pluginLoaded = (): Promise<void> => invoke("plugin_loaded");

export const pluginsOpened = (): Promise<void> => invoke("plugins_opened");

// What a failed start left out comes back with the next list.
export const pluginsResume = (): Promise<void> => invoke("plugins_resume");
