import { AGENTS_PLUGIN } from "../officialPlugins";
import { hasWent, useWent } from "./went";

/** Whether Tisty syncs with the files of the agents, and so shows what brings, syncs and approves. */
export const agentsWork = (): boolean => AGENTS_PLUGIN && !hasWent("agents");

export const useAgentsWork = (): boolean => !useWent("agents") && AGENTS_PLUGIN;
