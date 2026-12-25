import type { DocWritten } from "tisty-api";
import { call } from "../../sdk/bridge.ts";
import type { Entry } from "../core/entry.ts";

export const addToToday = ({ text, note }: Entry): Promise<DocWritten> =>
  call("docs.addEntry", { kind: "diary", text, ...(note && { note }) });
