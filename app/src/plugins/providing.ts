import type { OpenPlugin } from "../api/pluginOpened";
import type { Provider } from "./sharing";

const SHARES = "share.provider";

type Finder = (plugin: string) => Provider | undefined;

let finder: Finder | null = null;

// Whether a plugin has to run out of sight to be asked to share what the person sends through it.
export const mayShare = (plugin: OpenPlugin): boolean => plugin.granted.includes(SHARES);

export function setProviders(next: Finder | null) {
  finder = next;
}

export const providerOf = (plugin: string): Provider | undefined => finder?.(plugin);
