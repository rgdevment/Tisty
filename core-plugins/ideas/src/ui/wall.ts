import type { DocRead } from "tisty-api";
import { made, place, say } from "../../sdk/draw.ts";
import type { Note } from "../core/board.ts";
import { type Known, markOf } from "../core/marks.ts";
import type { Hung, Wall } from "../core/wall.ts";
import { marksBar } from "./bar.ts";
import { button } from "./dom.ts";
import { hanging } from "./hanging.ts";
import type { Mark } from "./mark.ts";
import { noticeLine, type Sent } from "./notice.ts";
import { type Answers, questions } from "./questions.ts";
import { markedBy, whyOf } from "./saying.ts";
import type { Shared, StickyActions } from "./sticky.ts";

export interface SheetView extends Shared {
  /** Null until it is read for the first time. */
  readonly read: { readonly doc: DocRead; readonly wall: Wall } | null;
  /** Why the last thing asked was not done, or null. What was read before stays. */
  readonly trouble: string | null;
  readonly sent: Sent | null;
  readonly docs: Known["docs"];
  readonly tasks: Known["tasks"];
  /** The key of the one just added, which takes the cursor. */
  readonly fresh: string | null;
}

type OnOne = Pick<StickyActions, "write" | "leave" | "drop" | "open" | "dropMarked">;
export interface Actions extends OnOne, Answers {
  add(): void;
  move(from: number, to: number): void;
  toTask(note: Note): void;
  unmark(notes: readonly Note[]): void;
}

const marksIn = (view: SheetView) => view.read?.doc.ideasFlagged ?? [];
const markedIn = (view: SheetView): readonly Note[] =>
  (view.read?.wall.notes ?? []).filter((note) => markOf(marksIn(view), note));

function markOn({ note }: Hung, view: SheetView): Mark | null {
  const mark = markOf(marksIn(view), note);
  if (!mark) return null;
  const { docs, tasks, words } = view;
  return {
    by: markedBy(mark.mark, words),
    why: whyOf(mark, { notes: view.read?.wall.notes ?? [], docs, tasks }, words),
    said: mark.mark.said,
  };
}

/** What is read of the sheet: its title, its marks, its notes and the questions over them. */
function readSheet(actions: Actions, again: () => void) {
  let view: SheetView | null = null;
  const marked = () => (view ? markedIn(view) : []);
  const title = made("h1");
  const add = button("", actions.add, { className: "link" });
  const header = made("header");
  const intro = made("p", { className: "intro" });
  const none = made("p", { className: "none" });
  const over = questions(actions, again);
  const wall = hanging(
    {
      ...actions,
      file: ({ note }) => over.file(note, view?.read?.doc.id ?? ""),
      toTask: ({ note }) => actions.toTask(note),
      unmark: ({ note }) => actions.unmark([note]),
    },
    again,
  );
  const bar = marksBar({
    unmark: () => actions.unmark(marked()),
    drop: () => (marked().length === 1 ? actions.dropAllMarked(marked()) : over.dropAll()),
  });

  return {
    /** Its pieces, with what just happened under the title. */
    drawn(now: SheetView, read: NonNullable<SheetView["read"]>, said: readonly (Element | null)[]) {
      view = now;
      const { words, reading } = now;
      const gone = markedIn(now);
      say(title, read.doc.title || words.ideas);
      say(add, words.add);
      place(header, [title, reading ? null : add]);
      say(intro, read.wall.intro);
      say(none, words.none);
      if (gone.length > 0) {
        const waiting = marksIn(now).filter((one) => gone.some((note) => markOf([one], note)));
        bar.update(waiting, gone.length, now);
      }
      wall.update(read.wall, (one) => markOn(one, now), now);
      over.update(now.docs, gone, words);
      return [
        header,
        ...said,
        gone.length > 0 ? bar.bar : null,
        read.wall.intro ? intro : null,
        read.wall.notes.length === 0 ? none : wall.list,
        ...over.boxes(),
      ];
    },
    settle: wall.settle,
  };
}

/** The page of ideas: loading, empty, read, or saying why it could not. */
export function openSheet(into: Element, actions: Actions): (view: SheetView) => void {
  let view: SheetView | null = null;
  const main = made("main");
  const loading = made("p", { className: "none loading" });
  const trouble = made("p", { className: "trouble", role: "alert" });
  const notice = noticeLine(actions.open);
  const sheet = readSheet(actions, () => view && draw(view));

  function draw(now: SheetView) {
    view = now;
    const { read, sent, words } = now;
    main.ariaBusy = read === null && now.trouble === null ? "true" : null;
    say(trouble, now.trouble ?? "");
    say(loading, words.loading);
    if (sent) notice.update(sent);
    const failed = now.trouble ? trouble : null;
    if (read) place(main, sheet.drawn(now, read, [sent ? notice.line : null, failed]));
    else place(main, [failed ?? loading]);
    if (!main.isConnected) into.append(main);
    if (read) sheet.settle(read.wall, now.fresh);
  }
  return draw;
}
