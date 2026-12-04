import { current } from "./current";

export type {
  Abilities,
  Chrome,
  Clicked,
  Edge,
  Held,
  Keys,
  LineKey,
  Moving,
  Platform,
  Pressed,
  Walk,
  Words,
} from "./contract";
export { current as platform };

/** @deprecated Ask `platform` for the capability instead; it goes once no one asks. */
export const onMac = current.name === "macos";
/** @deprecated Ask `platform` for the capability instead; it goes once no one asks. */
export const onWindows = current.name === "windows";
