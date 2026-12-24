import { each, made, place } from "../../sdk/draw.ts";
import type { Hung, Wall } from "../core/wall.ts";
import { type Lifted, lifting } from "./lift.ts";
import type { Mark } from "./mark.ts";
import { sliding } from "./slides.ts";
import { type Shared, type Sticky, type StickyActions, type StickyView, sticky } from "./sticky.ts";

interface Actions extends Omit<StickyActions, "lift" | "move"> {
  move(from: number, to: number): void;
}

/** The notes where they hang: each is kept by its key, follows the pointer and slides to its place. */
export function hanging(actions: Actions, changed: () => void) {
  const list = made("ul", { className: "wall" });
  const slide = sliding();
  let lifted: Lifted | null = null;
  let focused: string | null = null;
  const onNote: StickyActions = {
    ...actions,
    lift: lifting((next) => {
      lifted = next;
      changed();
    }, actions.move),
    move: (shown, by) => actions.move(shown, shown + by),
  };

  const drawn = each(
    ({ one }: StickyView) => one.key,
    ({ one }) => {
      const mine = sticky(one, onNote);
      return (view, shared: Shared) => {
        mine.update(view, shared);
        return mine;
      };
    },
  );
  let notes: readonly Sticky[] = [];

  return {
    list,
    update({ hung }: Wall, markOf: (one: Hung) => Mark | null, shared: Shared) {
      const views = hung.map((one, shown): StickyView => {
        const lift = lifted?.from === shown ? lifted : null;
        const target = !lift && lifted?.over === shown;
        return { one, shown, mark: markOf(one), lift, target };
      });
      notes = drawn(views, shared);
      place(
        list,
        notes.map((one) => one.item),
      );
    },
    /** Once they are on the page: they slide from where they were, and the one just added takes the cursor. */
    settle({ hung }: Wall, fresh: string | null) {
      slide(list, hung.map((one) => one.key).join("|"));
      if (fresh === focused) return;
      focused = fresh;
      notes[hung.findIndex((one) => one.key === fresh)]?.focus();
    },
  };
}
