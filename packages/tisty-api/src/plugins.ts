import type { TistyMethods } from "./contract";

// Up to 500 at a time, oldest first. While `next` is not null there are more: send it back as `after` for those that follow.
export interface Listed<Card> {
  readonly items: readonly Card[];
  readonly next: string | null;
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

export type SheetMethods = Pick<TistyMethods, "sheet.hold" | "sheet.resize">;

export type CardMethods = Pick<TistyMethods, "card.resize" | "card.openMenu" | "card.copyPath">;

export type StoreMethods = Pick<
  TistyMethods,
  "store.get" | "store.set" | "store.delete" | "store.list"
>;
