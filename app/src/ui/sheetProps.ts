import type { ReactNode, Ref } from "react";
import type { Asking } from "tisty-editor/edit";
import type { Design, Head, Sheet as SheetSize } from "tisty-editor/read";
import type { Signing } from "../crediting";
import type { Moved } from "../paging";
import type { Dated } from "./Dateline";
import type { StepsSeen } from "./dressing";
import type { CardsShown } from "./liveCards";
import type { Viewing } from "./liveSheet";
import type { Seat } from "./pageWriter";
import type { Left } from "./sheetCaret";

export type PutsBack = ((words: string) => boolean) | null;

export type SheetProps = {
  readonly file?: string;
  readonly fileNow?: () => string | null | undefined;
  /** The file a page opened with none took since, by which its blocks are lent; the sheet itself stays the one it was. */
  readonly lentFile?: string;
  readonly seat?: Seat;
  readonly value: string;
  readonly label: string;
  readonly reading?: boolean;
  readonly seek?: number;
  readonly anchor?: string;
  readonly above?: ReactNode;
  readonly below?: ReactNode;
  readonly belowFolds?: boolean;
  readonly onSeen?: (at: number) => void;
  readonly onWrite: (text: string) => void;
  readonly onSettle?: (before: string, now: string, renamed?: readonly [string, string][]) => void;
  readonly onOwn?: (file: string) => void;
  readonly onFail?: (problem: unknown) => void;
  /** Keeps the words of this file even after the sheet has gone on to another one. */
  readonly onKeep?: (words: string) => void;
  /** Keeps aside words this file has no place for: whoever shows a sheet offers them back too. */
  readonly onAside: (words: string) => void;
  /** Puts words over the page as a step of the person's own, so Ctrl+Z gives back whatever was written since. */
  readonly putsBack?: Ref<PutsBack>;
  readonly onNote?: (text: string) => void;
  readonly onDoc?: (file: string, heading?: string) => void;
  readonly onTag?: (tag: string) => void;
  readonly onDesign?: (design: Design) => void;
  readonly onOpen?: (reference: string) => void;
  readonly onOutline?: (heads: Head[]) => void;
  readonly cardsShown?: CardsShown;
  readonly onTask?: (id: string) => void;
  readonly onTaskDone?: (id: string, title: string) => void;
  readonly onTaskStep?: (id: string, step: string, done: boolean) => void;
  readonly draw?: (body: string, placed: boolean) => Promise<string>;
  readonly onPart?: (title: string) => Promise<string | null>;
  readonly again?: string;
  readonly onInsert?: (put: ((file: string, title: string) => boolean) | null) => void;
  readonly onOrder?: (move: ((file: string, before: string | null) => Moved) | null) => void;
  readonly asking?: Asking;
  readonly stepDates?: StepsSeen;
  readonly signing?: Signing;
  readonly kept?: boolean;
  readonly inline?: boolean;
  readonly shaping?: boolean;
  /** An agent's file: the middle of its card, with no paper of its own. */
  readonly agent?: boolean;
  // Whoever holds the page turns its view; left out, only Ctrl+E turns it.
  readonly view?: Viewing;
  readonly more?: ReactNode;
  readonly sheet?: SheetSize;
  readonly design?: Design;
  readonly lang?: string | null;
  /** The page as it is drawn, for whoever prints it the way it is seen. */
  readonly onPage?: (page: Window | null) => void;
  readonly lately?: readonly [number, number] | null;
  readonly looking?: number;
  // Only a document is written whole; a task's page keeps the sections of its template.
  readonly wholeable?: boolean;
  // The folder the document sits in, for the windows it opens.
  readonly place?: string;
  // Each new count opens the whole document, or leaves it when it is open.
  readonly wholeAsked?: number;
  // Each new count chooses every word: the block being written, or the page as read.
  readonly allAsked?: number;
  readonly dated?: Dated;
  readonly left?: Left;
};
