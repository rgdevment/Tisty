import { type Among, dropped, type Note } from "../core/board.ts";
import { unmark } from "./ideas.ts";
import type { Keeper } from "./unsaved.ts";

/** Takes the marks off these ideas, and reads the sheet again to show it. */
export async function unmarkAll(keep: Keeper, notes: readonly Note[]): Promise<void> {
  for (const note of notes) await unmark(keep.id, note);
  await keep.look();
}

/** Deletes these ideas, and then the marks they had: an idea still on the sheet keeps its mark. */
export async function dropMarked(
  keep: Keeper,
  notes: readonly Note[],
  among?: Among,
): Promise<void> {
  for (const note of notes) keep.change(dropped(note, among));
  if (await keep.flush()) await unmarkAll(keep, notes);
}
