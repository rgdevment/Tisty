import { current } from "./current";

export type { Held, Keys, Platform } from "./contract";
export { current as platform };

/** @deprecated Ask `platform` for the capability instead; it goes once no one asks. */
export const onMac = current.name === "macos";
/** @deprecated Ask `platform` for the capability instead; it goes once no one asks. */
export const onWindows = current.name === "windows";
