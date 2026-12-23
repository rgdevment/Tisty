// Written by scripts/plugin-kit.mjs from what crates/tisty-plugin/src/calls declares: do not edit.
import type {
  Answered,
  BlockChangedArgs,
  BlockDecidedArgs,
  BlockDrawArgs,
  BlockGetArgs,
  BlockHoldArgs,
  BlockOpenArgs,
  BlockProposeArgs,
  BlockResizeArgs,
  BlockSaid,
  BlockSetDrawingArgs,
  BlockUpdateArgs,
  DocRead,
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
  DocWritten,
  Drawing,
  EntryMoved,
  EventsChangedArgs,
  FileFacts,
  LinkCard,
  LinksGetCardArgs,
  LinksGetFileArgs,
  LinksGetNetworkArgs,
  LinksGetPreviewArgs,
  ListOfDocCard,
  ListOfFolderCard,
  ListOfListCard,
  ListOfTaskCard,
  ListOfTaskNote,
  ListOfTaskRecord,
  Network,
  NoteWritten,
  Preview,
  SomeOfBlockFound,
  SomeOfDocFound,
  SomeOfTaskFound,
  TaskRead,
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
  TaskWritten,
  UiCopyArgs,
  UiOpenArgs,
  UiSaveArgs,
  UiSetItemsArgs,
} from "./contract";

export interface TistyMethods {
  /**
   * Gives the block this page draws, or this window works on. In its window it says the words the
   * window last knew: those it opened with, those written from it, or those block.update was
   * refused over as changed. A change made in the document meanwhile is learnt from that refusal.
   * The next block.update goes over the words it gives. Permission `ui.blocks` (minimal). Since
   * 1.0.
   */
  "block.get": { args: BlockGetArgs; value: BlockSaid };
  /**
   * Says the block's window holds words not saved, so Tisty asks before it closes. Tisty asks
   * before the window closes and before it quits. A page that stops holds nothing any more.
   * Permission `ui.blocks` (minimal). Since 1.0.
   */
  "block.hold": { args: BlockHoldArgs; value: null };
  /**
   * Opens the block: its window, or what a press on it opens. Once for a click or a key in the
   * block's own frame, within a second. Do not send it for a press on a control of the block's own.
   * Permission `ui.blocks` (minimal). Since 1.0.
   */
  "block.open": { args: BlockOpenArgs; value: null };
  /**
   * Shows the person a change to the block, which Tisty writes once they accept. The answer only
   * says it was heard. What the person decided comes later, as block.decided. Permission
   * `ui.blocks` (minimal). Since 1.0.
   */
  "block.propose": { args: BlockProposeArgs; value: null };
  /**
   * Makes the block as tall as what it draws. Past the limits it stays at them, and a block that
   * keeps growing by itself is held where it got to. Permission `ui.blocks` (minimal). Since 1.0.
   */
  "block.resize": { args: BlockResizeArgs; value: null };
  /**
   * Lends Tisty the drawing, so the person can look at it large among the page's pictures. Tisty
   * keeps the last one, and only as an image. From then on a press on the block while the document
   * is written opens its words in place. Permission `ui.blocks` (minimal). Since 1.0.
   */
  "block.setDrawing": { args: BlockSetDrawingArgs; value: null };
  /**
   * Writes the block in its document, over the words the plugin last knew it by. Those are the ones
   * block.get gave last, or the last ones written from this window. To write over what changed
   * meanwhile, ask block.get first. Permission `blocks.write` (medium). Since 1.0.
   */
  "block.update": { args: BlockUpdateArgs; value: null };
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
   * Copies the link of a task or a document, a text or an image for the person to paste. Once for a
   * click or a key in the frame that asks, within a second. A link is answered the same whether or
   * not it was copied, so a plugin learns nothing it could not read. Permission `ui.copy` (medium).
   * Since 1.0.
   */
  "ui.copy": { args: UiCopyArgs; value: null };
  /**
   * Opens a task, a document, a tag, a file or the plugin's own settings in Tisty. It answers the
   * same whether or not there is such a thing, so a plugin learns nothing it could not read.
   * Permission `ui.open` (minimal). Since 1.0.
   */
  "ui.open": { args: UiOpenArgs; value: null };
  /**
   * Saves a file the plugin made where the person says, in Tisty's own dialog. Once for a click or
   * a key in the frame that asks, within a second. Tisty paints a png or a jpg from the SVG, at
   * twice its size where that fits and a jpg on white; an svg is saved without what it could run or
   * fetch. The plugin is never told where it was saved. Permission `ui.save` (medium). Since 1.0.
   */
  "ui.save": { args: UiSaveArgs; value: Answered };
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
   * Tells the block's page what the person is writing in it, so it draws along. It comes while the
   * words are written in place, and once more with the saved ones when they are left as they were.
   * Permission `ui.blocks` (minimal). Since 1.0.
   */
  "block.changed": { args: BlockChangedArgs; value: null };
  /**
   * Tells the block's window what the person decided on its proposal.  Permission `ui.blocks`
   * (minimal). Since 1.0.
   */
  "block.decided": { args: BlockDecidedArgs; value: null };
  /**
   * Asks the block's picture page for one block as an SVG, for paper, Word, the web and Folio.
   * Answered late or in another way, the block leaves as its code. A page that says it cannot draw
   * one is still asked for the next. Permission `ui.blocks` (minimal). Since 1.0.
   */
  "block.draw": { args: BlockDrawArgs; value: Drawing };
  /**
   * Tells the plugin that something changed, here or on another computer. It says how things ended,
   * not each step, and only while a page of the plugin is open: read once when it opens. While the
   * page has not answered one, the next ones of its kind are told together. Permission
   * `events.hear` (minimal). Since 1.0.
   */
  "events.changed": { args: EventsChangedArgs; value: null };
}
