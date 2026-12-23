import type { TistyMethods } from "./contract";

// Up to 500 at a time, oldest first. While `next` is not null there are more: send it back as `after` for those that follow.
export interface Listed<Card> {
  readonly items: readonly Card[];
  readonly next: string | null;
}

// Who worked on a task, under agents.sessions and tasks.read both. `lead` is the last session that led it, known on this
// computer alone and for a week: when it last wrote the task's state, whether it is still open, and whether it still
// counts as leading. Nothing names a session: two of the same client on one computer are told as one in `items`.
export interface TaskSessions extends Listed<TaskClient> {
  readonly lead: { readonly at: string; readonly open: boolean; readonly leading: boolean } | null;
}

export interface TaskClient {
  readonly client: string | null;
  readonly firstAt: string;
  readonly lastAt: string;
  readonly notes: number;
  readonly records: number;
}

export interface SessionMethods {
  "agents.listSessions": { args: { task: string }; value: TaskSessions };
}

export interface ReadMethods {
  "tasks.list": TistyMethods["tasks.list"];
  "tasks.listLists": TistyMethods["tasks.listLists"];
  "tasks.get": TistyMethods["tasks.get"];
  "docs.list": TistyMethods["docs.list"];
  "docs.get": TistyMethods["docs.get"];
  "docs.listFolders": TistyMethods["docs.listFolders"];
  "tasks.search": TistyMethods["tasks.search"];
  "docs.search": TistyMethods["docs.search"];
  "docs.listBlocks": TistyMethods["docs.listBlocks"];
  "sync.check": TistyMethods["sync.check"];
}

export type SettingsMethods = Pick<TistyMethods, "settings.get">;

export type RoundMethods = Pick<TistyMethods, "sync.run">;

export type LeaveMethods = Pick<TistyMethods, "ui.leave">;

export type NetworkMethods = Pick<TistyMethods, "network.fetch">;

export type WriteMethods = Pick<
  TistyMethods,
  "tasks.create" | "tasks.update" | "tasks.updateSteps" | "tasks.addNote"
>;

export type DocWriteMethods = Pick<
  TistyMethods,
  "docs.update" | "docs.append" | "docs.addEntry" | "docs.create" | "docs.unflag" | "docs.moveEntry"
>;

export type LinkMethods = Pick<
  TistyMethods,
  "links.getNetwork" | "links.getCard" | "links.getFile" | "links.getPreview"
>;

export type JournalMethods = Pick<TistyMethods, "tasks.listNotes" | "tasks.listRecords">;

// What a sheet may ask. "sheet.resize", laid out by days: how tall it is. "sheet.hold", drawing the document itself: the
// whole text as it would write it, said at each change and before its docs.update, or null if there is nothing left. If the
// page goes before that write lands, Tisty makes it, under the same rules; refused, the words wait for the person.
export interface SheetMethods {
  "sheet.resize": { args: { height: number }; value: null };
  "sheet.hold": { args: { text: string | null }; value: null };
}

export type CardMethods = Pick<TistyMethods, "card.resize" | "card.openMenu" | "card.copyPath">;

export type StoreMethods = Pick<
  TistyMethods,
  "store.get" | "store.set" | "store.delete" | "store.list"
>;
