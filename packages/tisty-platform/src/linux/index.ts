import type { Platform } from "../contract";
import { ctrlKeys } from "../ctrl/keys";

// Today's "neither Mac nor Windows": what vitest's window gets, and every other system with it.
export const linux: Platform = {
  name: "linux",
  keys: ctrlKeys,
};
