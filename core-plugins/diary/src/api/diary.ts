import type { DocWritten } from "tisty-api";
import { call } from "../../sdk/bridge.ts";
import type { Entry } from "../core/entry.ts";

/** Adds an entry to today, and gives back the page it is on. */
export const addToToday = ({ text, note }: Entry): Promise<DocWritten> =>
  call("docs.addEntry", { kind: "diary", text, ...(note && { note }) });
