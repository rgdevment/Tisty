import type { UiOpenArgs } from "tisty-api";
import { made, place, say } from "../../sdk/draw.ts";
import { whenOf } from "../core/note.ts";
import type { Hung } from "../core/wall.ts";
import type { Words } from "../words/index.ts";
import { flag } from "./dom.ts";
import { type Mark, markStrip } from "./mark.ts";
import { movable } from "./moving.ts";
import { type Pose, paper } from "./paper.ts";
import { noteTools } from "./tools.ts";
import { writing } from "./writing.ts";

export interface StickyView extends Pose {
  readonly one: Hung;
  readonly mark: Mark | null;
}

export interface Shared {
  readonly words: Words;
  readonly language: string;
  readonly reading: boolean;
}

export interface StickyActions {
  lift(shown: number, x: number, y: number): void;
  move(shown: number, by: number): void;
  write(one: Hung, text: string): void;
  leave(one: Hung, text: string): void;
  drop(one: Hung): void;
  file(one: Hung): void;
  toTask(one: Hung): void;
  open(at: UiOpenArgs): void;
  dropMarked(one: Hung): void;
  unmark(one: Hung): void;
}

export interface Sticky {
  readonly item: HTMLLIElement;
  update(view: StickyView, shared: Shared): void;
  focus(): void;
}

const looksAs = (one: StickyView, other: StickyView): boolean =>
  one.one.note.text === other.one.note.text &&
  one.shown === other.shown &&
  one.target === other.target &&
  !one.lift &&
  !other.lift &&
  !one.mark &&
  !other.mark;

const speaksAs = (one: Shared, other: Shared): boolean =>
  one.words === other.words && one.language === other.language && one.reading === other.reading;

/** An idea as a note on the wall. It keeps its nodes, so what is being written is never drawn over. */
export function sticky(first: Hung, actions: StickyActions): Sticky {
  let view: StickyView = { one: first, shown: 0, mark: null, lift: null, target: false };
  let shared: Shared | null = null;

  const { item, hold, pose } = paper(first);
  const corner = made("span", { className: "corner" }, "◆");
  const when = made("p", { className: "when" });
  const read = made("p", { className: "words" });
  const words = writing(first.note.text, {
    typed: () => arrange(),
    write: (text) => actions.write(view.one, text),
    leave: (text) => actions.leave(view.one, text),
  });
  const tools = noteTools(item, {
    file: () => actions.file(view.one),
    task: () => actions.toTask(view.one),
    drop: () => actions.drop(view.one),
  });
  const mark = markStrip({
    open: actions.open,
    drop: () => actions.dropMarked(view.one),
    unmark: () => actions.unmark(view.one),
  });
  movable(item, {
    may: () => shared?.reading === false,
    lift: (x, y) => actions.lift(view.shown, x, y),
    move: (by) => actions.move(view.shown, by),
  });

  const arrange = () => {
    if (!shared) return;
    const { reading } = shared;
    const [marked, works] = [view.mark !== null, !reading && !view.mark];
    place(item, [
      hold,
      marked ? corner : null,
      when,
      reading ? read : words.box,
      marked ? mark.strip : null,
      works ? words.left() : null,
      works ? tools.tools : null,
    ]);
  };

  return {
    item,
    focus: () => words.box.focus(),
    update(next, more) {
      const same = shared !== null && looksAs(view, next) && speaksAs(shared, more);
      view = next;
      shared = more;
      if (same) return;
      const { heading, text } = next.one.note;
      words.update(text, more.words.words);
      say(read, text);
      say(when, whenOf(heading, more.language));
      tools.update(more.words, text !== "");
      if (next.mark) {
        corner.title = next.mark.by;
        mark.update(next.mark, more.words, more.reading);
      }
      flag(item, "marked", next.mark !== null);
      pose(next);
      arrange();
    },
  };
}
