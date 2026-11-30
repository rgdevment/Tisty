import type { Word } from "./locales";

type Bringer = "plugin" | "extension";
type Said = "pill" | "twice" | "ask" | "extras" | "mendGo" | "mendOut" | "detail";

const BY = new Map<string, Bringer>([
  ["claude-code", "plugin"],
  ["gemini-cli", "extension"],
]);

const WORDS: Record<Bringer, Record<Said, Word>> = {
  plugin: {
    pill: "hooksPlugged",
    twice: "hooksTwice",
    ask: "hooksAskPlugin",
    extras: "extrasByPlugin",
    mendGo: "mendHooksGo",
    mendOut: "mendHooksOut",
    detail: "wiredHooksBrought",
  },
  extension: {
    pill: "hooksPluggedExtension",
    twice: "hooksTwiceExtension",
    ask: "hooksAskExtension",
    extras: "extrasByExtension",
    mendGo: "mendHooksGoExtension",
    mendOut: "mendHooksOutExtension",
    detail: "wiredHooksBroughtExtension",
  },
};

const bringerOf = (id: string): Bringer | undefined => BY.get(id.slice(id.lastIndexOf(":") + 1));

export const broughtSaid = (id: string, said: Said): Word | undefined => {
  const by = bringerOf(id);
  return by && WORDS[by][said];
};

export const asksOf = (all: readonly { id: string }[]): Word[] => [
  ...new Set(all.flatMap((one) => broughtSaid(one.id, "ask") ?? [])),
];

export const BROUGHT_ELSEWHERE = ["hooksByPlugin", "hooksByExtension"];
export const NOT_BROUGHT = ["hooksNotByPlugin", "hooksNotByExtension"];
export const RECORDS_UNREAD = ["hooksRecordUnread", "hooksExtensionUnread"];

export const connectedByPlugin = (e: unknown): boolean =>
  (e as { code?: string } | null | undefined)?.code === "wiredByPlugin";
