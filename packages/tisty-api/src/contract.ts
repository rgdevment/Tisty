// Written by scripts/plugin-kit.mjs from what crates/tisty-plugin/src/calls declares: do not edit.
import type {
  CaptureKeepArgs,
  CardChangedArgs,
  CardOpenMenuArgs,
  CardResizeArgs,
  CommandRunArgs,
  DocsAddEntryArgs,
  DocsAppendArgs,
  DocsCreateArgs,
  DocsGetArgs,
  DocsListArgs,
  DocsListBlocksArgs,
  DocsListFoldersArgs,
  DocsMoveEntryArgs,
  DocsSearchArgs,
  DocsUnflagArgs,
  DocsUpdateArgs,
  EventsChangedArgs,
  LinksGetCardArgs,
  LinksGetFileArgs,
  LinksGetNetworkArgs,
  LinksGetPreviewArgs,
  LookChangedArgs,
  NetworkFetchArgs,
  NoticesShowArgs,
  PingArgs,
  PlatformListWslArgs,
  ProcessesRunArgs,
  SettingsChangedArgs,
  SettingsGetArgs,
  StoreDeleteArgs,
  StoreGetArgs,
  StoreListArgs,
  StoreSetArgs,
  SyncCheckArgs,
  TasksAddNoteArgs,
  TasksCreateArgs,
  TasksGetArgs,
  TasksListArgs,
  TasksListListsArgs,
  TasksListNotesArgs,
  TasksListRecordsArgs,
  TasksSearchArgs,
  TasksUpdateArgs,
  TasksUpdateStepsArgs,
  TreeShowArgs,
  UiCopyArgs,
  UiOpenArgs,
  UiSetItemsArgs,
} from "./args";
import type {
  ChangedData,
  Deleted,
  DocRead,
  DocWritten,
  EntryMoved,
  Fetched,
  FileFacts,
  InvalidData,
  LacksData,
  LinkCard,
  ListOfDocCard,
  ListOfFolderCard,
  ListOfKey,
  ListOfListCard,
  ListOfTaskCard,
  ListOfTaskNote,
  ListOfTaskRecord,
  ListOfWslDistro,
  Network,
  NoteWritten,
  Preview,
  ProcessEnded,
  Shown,
  SomeOfBlockFound,
  SomeOfDocFound,
  SomeOfTaskFound,
  Stored,
  SyncState,
  TaskRead,
  TaskWritten,
  UnfitData,
} from "./shapes";

export interface RefusalData {
  readonly absent: LacksData;
  readonly barred: LacksData;
  readonly changed: ChangedData;
  readonly denied: LacksData;
  readonly invalid: InvalidData;
  readonly unfit: UnfitData;
}

export interface TistyMethods {
  /**
   * Lists the documents the plugin reaches. Up to 500 at a time, oldest first, without their words.
   * A locked or archived one comes only with docs.locked. A folder that is not there, or out of its
   * reach, gives none. Permission `docs.read` (minimal) or `docs.private` (risky). Since 1.0.
   */
  "docs.list": { args: DocsListArgs; value: ListOfDocCard };
  /**
   * Reads one document the plugin reaches. A locked or archived document is read only with
   * docs.locked. Permission `docs.read` (minimal) or `docs.private` (risky). Since 1.0.
   */
  "docs.get": { args: DocsGetArgs; value: DocRead };
  /**
   * Lists the folders the plugin reaches. In the person's order. They come all at once. Permission
   * `docs.read` (minimal). Since 1.0.
   */
  "docs.listFolders": { args: DocsListFoldersArgs; value: ListOfFolderCard };
  /**
   * Puts a text in place of all a document says. Only while print names what it says now. Tisty
   * keeps what it said before in its history, and tells the person unless the entry is their own.
   * Permission `docs.write` (medium). Since 1.0.
   */
  "docs.update": { args: DocsUpdateArgs; value: DocWritten };
  /**
   * Adds a text at the end of a document. Tisty keeps what it said before in its history, and tells
   * the person unless the entry is their own. Permission `docs.write` (medium). Since 1.0.
   */
  "docs.append": { args: DocsAppendArgs; value: DocWritten };
  /**
   * Adds an entry to a type, the way that type is written. Under today for a type written by days,
   * or one more for a type written by entries. The type says whose word an entry is: the person's
   * own, through an official plugin, or the plugin's. An idea or a note holds up to 140 characters.
   * Permission `docs.write` (medium). Since 1.0.
   */
  "docs.addEntry": { args: DocsAddEntryArgs; value: DocWritten };
  /**
   * Creates a document in a folder the plugin reaches, or loose. Tisty tells the person. Permission
   * `docs.write` (medium). Since 1.0.
   */
  "docs.create": { args: DocsCreateArgs; value: DocWritten };
  /**
   * Lifts the mark an assistant left on an idea. The words stay as they are. Permission
   * `docs.write` (medium). Since 1.0.
   */
  "docs.unflag": { args: DocsUnflagArgs; value: DocWritten };
  /**
   * Moves an entry from a document written by entries, such as the ideas, to a task, another
   * document or the diary. It is written there first and taken off here next, so it may be in both
   * places, never in none: removed says which. A task also needs tasks.write. Through an official
   * plugin it stays the person's own word, and in the diary it always is. Another plugin may take
   * it only to a document that already has ideas. Permission `docs.write` (medium). Since 1.0.
   */
  "docs.moveEntry": { args: DocsMoveEntryArgs; value: EntryMoved };
  /**
   * Searches the documents the plugin reads, best match first. It looks in titles and words with
   * Tisty's own search, and never says that something out of reach matched. A locked or archived
   * document is found only with docs.locked. Permission `docs.read` (minimal) or `docs.private`
   * (risky). Since 1.0.
   */
  "docs.search": { args: DocsSearchArgs; value: SomeOfDocFound };
  /**
   * Finds the plugin's own blocks in the documents it reads. The mermaid and mmd blocks are the
   * plugin's own only while it draws them. An archived document is never looked at, and a locked
   * one only with docs.locked. Permission `docs.read` (minimal) or `docs.private` (risky), and also
   * `ui.blocks` (minimal). Since 1.0.
   */
  "docs.listBlocks": { args: DocsListBlocksArgs; value: SomeOfBlockFound };
  /**
   * Reads the links between the tasks and the documents the plugin reaches. With the tags and the
   * files beside them. It is null while Tisty has not read the links yet. Permission `links.read`
   * (minimal). Since 1.0.
   */
  "links.getNetwork": { args: LinksGetNetworkArgs; value: Network | null };
  /**
   * Reads what is beside one task or document. It names only what the plugin reaches. It is null
   * for a tag or a file, and while Tisty has not read the links yet. Permission `links.read`
   * (minimal). Since 1.0.
   */
  "links.getCard": { args: LinksGetCardArgs; value: LinkCard | null };
  /**
   * Reads the size of a file beside something the plugin reaches.  Permission `links.read`
   * (minimal). Since 1.0.
   */
  "links.getFile": { args: LinksGetFileArgs; value: FileFacts };
  /**
   * Reads a small picture of a file beside something the plugin reaches. It is null for what is no
   * picture, or is not on this computer. Permission `links.read` (minimal). Since 1.0.
   */
  "links.getPreview": { args: LinksGetPreviewArgs; value: Preview | null };
  /**
   * Opens Tisty's own menu of one place of the document, to pause or resume it. It opens once for a
   * click or a key in the card, within a second, and never out of the card. Tisty draws it, names
   * the place and does what the person chooses. It answers the same whatever they choose, or if
   * there is nothing to choose there. Permission `ui.cards` (minimal). Since 1.0.
   */
  "card.openMenu": { args: CardOpenMenuArgs; value: null };
  /**
   * Says how tall the plugin's card over a document is. Say it once the card is drawn and after
   * each card.changed. A page with no height is one the browser slows down, so measure it there and
   * then, not when it is told of a new size. Tisty keeps the height for each document and opens it
   * so the next time. Permission `ui.cards` (minimal). Since 1.0.
   */
  "card.resize": { args: CardResizeArgs; value: null };
  /**
   * Sends a request to a host the person approved. Tisty sends it, since a frame reaches nothing by
   * itself. A redirect is followed only to another approved host. Permission `network` (risky).
   * Since 1.0.
   */
  "network.fetch": { args: NetworkFetchArgs; value: Fetched };
  /**
   * Shows a notice of the system under the plugin's own name. None goes out while the person writes
   * in focus mode. A newer one of the plugin takes the place of the last. Permission `notices.show`
   * (medium). Since 1.0.
   */
  "notices.show": { args: NoticesShowArgs; value: Shown };
  /**
   * Lists every Linux the person has on Windows. It reads what is registered and what runs, and
   * starts none. They come all at once. Permission `platform.wsl` (critical). Since 1.0.
   */
  "platform.listWsl": { args: PlatformListWslArgs; value: ListOfWslDistro };
  /**
   * Asks the person to run a script once on this computer. They read it whole every time, and a yes
   * is never remembered. It reads no input and runs in an empty folder of its own. When it ends, or
   * the plugin or Tisty does, Tisty ends what it started too, but for what steps out on purpose.
   * Permission `processes.run` (critical). Since 1.0.
   */
  "processes.run": { args: ProcessesRunArgs; value: ProcessEnded };
  /**
   * Reads what the person chose for this plugin. Every setting its manifest names, each with its
   * default where nothing was chosen. Only the person writes them. When one changes, Tisty calls
   * the plugin with settings.changed. Permission `settings.own` (minimal). Since 1.0.
   */
  "settings.get": {
    args: SettingsGetArgs;
    value: Readonly<Record<string, boolean | string | number | null>>;
  };
  /**
   * Reads what the plugin kept under a name. What a plugin keeps is its own, stays on this computer
   * and leaves with the plugin. Permission `store.own` (minimal). Since 1.0.
   */
  "store.get": { args: StoreGetArgs; value: Stored };
  /**
   * Keeps something under a name, in place of what was there. It is never synced to the person's
   * other computers, so a plugin has to work with nothing kept. Permission `store.own` (minimal).
   * Since 1.0.
   */
  "store.set": { args: StoreSetArgs; value: null };
  /**
   * Lets go of what the plugin kept under a name. Every other name stays as it is. Permission
   * `store.own` (minimal). Since 1.0.
   */
  "store.delete": { args: StoreDeleteArgs; value: Deleted };
  /**
   * Lists the names the plugin kept something under. In alphabetical order. They come all at once.
   * Permission `store.own` (minimal). Since 1.0.
   */
  "store.list": { args: StoreListArgs; value: ListOfKey };
  /**
   * Tells how this computer syncs and when it last did. It never tells where, with whom or under
   * which account. Permission `sync.status` (medium). Since 1.0.
   */
  "sync.check": { args: SyncCheckArgs; value: SyncState };
  /**
   * Lists the tasks the plugin reaches. Up to 500 at a time, oldest first. One that was dropped, or
   * put out of sight, is never told. A list that is not there, or out of its reach, gives none.
   * Permission `tasks.read` (minimal). Since 1.0.
   */
  "tasks.list": { args: TasksListArgs; value: ListOfTaskCard };
  /**
   * Reads one task whole: its description, its steps and its page. An open one or a done one.
   * Permission `tasks.read` (minimal). Since 1.0.
   */
  "tasks.get": { args: TasksGetArgs; value: TaskRead };
  /**
   * Lists the lists of tasks the plugin reaches. In the person's order. They come all at once.
   * Permission `tasks.read` (minimal). Since 1.0.
   */
  "tasks.listLists": { args: TasksListListsArgs; value: ListOfListCard };
  /**
   * Creates a task in a list the plugin reaches. Tisty writes it as this computer's agent and tells
   * the person. Permission `tasks.write` (medium). Since 1.0.
   */
  "tasks.create": { args: TasksCreateArgs; value: TaskWritten };
  /**
   * Changes the title, the days or the list of a task an assistant owns. What is left out stays as
   * it was. Asking for what it already says writes nothing. Tisty writes it as this computer's
   * agent and tells the person. Permission `tasks.write` (medium). Since 1.0.
   */
  "tasks.update": { args: TasksUpdateArgs; value: TaskWritten };
  /**
   * Adds, ticks and unticks the steps of a task an assistant owns. All in one go, or nothing.
   * Permission `tasks.write` (medium). Since 1.0.
   */
  "tasks.updateSteps": { args: TasksUpdateStepsArgs; value: TaskWritten };
  /**
   * Leaves a note in a task's journal. Also on a task of the person's. Tisty writes it as this
   * computer's agent and tells the person. Permission `tasks.write` (medium). Since 1.0.
   */
  "tasks.addNote": { args: TasksAddNoteArgs; value: NoteWritten };
  /**
   * Lists the notes in a task's journal. Newest first, each cut past 10,000 characters. A secret
   * Tisty knows by its shape comes cut out. Permission `tasks.journal` (medium) and `tasks.read`
   * (minimal). Since 1.0.
   */
  "tasks.listNotes": { args: TasksListNotesArgs; value: ListOfTaskNote };
  /**
   * Lists the pull requests, issues and pending items filed on a task. They come all at once.
   * Permission `tasks.journal` (medium) and `tasks.read` (minimal). Since 1.0.
   */
  "tasks.listRecords": { args: TasksListRecordsArgs; value: ListOfTaskRecord };
  /**
   * Searches the tasks the plugin reads, open and done, in the order the window shows them. It
   * finds a task by what tasks.get tells of it: its title, description, tags, steps and, where
   * docs.read reaches it, its page. It never says that something out of reach matched. Permission
   * `tasks.read` (minimal). Since 1.0.
   */
  "tasks.search": { args: TasksSearchArgs; value: SomeOfTaskFound };
  /**
   * Says which rows a folder of Tisty's own shows in the sidebar. Tisty draws them. The words come
   * from the manifest: only the names of agents and skills are free. A row that names what the
   * plugin may not read, or what is not under the root, is left out without a word, and a document
   * of the folder that no row names goes at the end, so none is hidden. Tisty keeps the last tree
   * on this computer and shows it when it opens, until the plugin is turned off, removed or
   * updated. One plugin draws a folder at a time: Tisty's own first, and otherwise the first by its
   * id. Permission `ui.trees` (minimal). Since 1.0.
   */
  "tree.show": { args: TreeShowArgs; value: null };
  /**
   * Copies the link of a task or a document. It copies once for each click or key in the frame that
   * asks, within a second of it, and otherwise nothing. It answers the same whether or not it
   * copied, so a plugin learns nothing it could not read. Permission `ui.copy` (medium). Since 1.0.
   */
  "ui.copy": { args: UiCopyArgs; value: null };
  /**
   * Opens a task, a document, a tag, a file or the plugin's own settings in Tisty. It answers the
   * same whether or not there is such a thing, so a plugin learns nothing it could not read.
   * Permission `ui.open` (minimal). Since 1.0.
   */
  "ui.open": { args: UiOpenArgs; value: null };
  /**
   * Shows, hides, disables, marks or counts the plugin's own entries. Only what its manifest
   * declares, and never its words: titles and reasons come from the manifest. It lasts while the
   * plugin is on, so a plugin says it again when it starts. Permission `ui.bars` (minimal) or
   * `ui.views` (minimal). Since 1.0.
   */
  "ui.setItems": { args: UiSetItemsArgs; value: null };
}

export interface PluginMethods {
  /**
   * Tells the plugin that something changed, here or on another computer. It says how things ended,
   * not each step, and only while a page of the plugin is open: read once when it opens. While the
   * page has not answered one, the next ones of its kind are told together. Permission
   * `events.hear` (minimal). Since 1.0.
   */
  "events.changed": { args: EventsChangedArgs; value: null };
  /**
   * Hands the plugin what the person wrote in one of its modes of the quick capture. To answer is
   * to say the words are kept, so answer once they are written. With an error or no answer they
   * stay in the capture and the person may send them again: the same words can come twice, and are
   * never lost. A plugin with no commands has its page opened when the person chooses the mode and
   * closed a minute after its last answer: what is not written by then is lost. Permission
   * `ui.capture` (risky). Since 1.0.
   */
  "capture.keep": { args: CaptureKeepArgs; value: null };
  /**
   * Tells a card to look at its document again. It comes when any of these changes, and with the
   * same ones when the words or the files of the document did. The first ones come in the hello of
   * the page, as card. Another document is another page. Permission `ui.cards` (minimal). Since
   * 1.0.
   */
  "card.changed": { args: CardChangedArgs; value: null };
  /**
   * Runs one of the plugin's commands, which the person chose. Answer when it is done. Until then
   * the plugin may open and ask what a click of the person lets it. Permission `ui.commands`
   * (minimal). Since 1.0.
   */
  "command.run": { args: CommandRunArgs; value: null };
  /**
   * Tells the plugin that Tisty changed its colors or its language. The first ones come in the
   * hello a page starts with, in the same shape. No permission. Since 1.0.
   */
  "look.changed": { args: LookChangedArgs; value: null };
  /**
   * Asks the plugin whether it still answers. Any answer will do. A page that gives none stops, and
   * Tisty tells the person. No permission. Since 1.0.
   */
  ping: { args: PingArgs; value: null };
  /**
   * Tells the plugin that the person changed one of its settings. In whichever window they did.
   * Read them again with settings.get. Permission `settings.own` (minimal). Since 1.0.
   */
  "settings.changed": { args: SettingsChangedArgs; value: null };
}
