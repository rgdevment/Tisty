import {
  type Among,
  added,
  amongOf,
  bornHeading,
  type Change,
  dropped,
  introOf,
  type Note,
  notesOf,
  ordered,
  rewritten,
  shifted,
} from "./board.ts";

/** An idea where it hangs, with what tells it from its equals. */
export interface Hung {
  readonly note: Note;
  readonly among: Among;
  /** Which one it is among those with its heading. */
  readonly nth: number;
  readonly key: string;
}

export interface Wall {
  readonly intro: string;
  /** As the sheet has them, the oldest first. */
  readonly notes: readonly Note[];
  /** As they are shown, the newest first. */
  readonly hung: readonly Hung[];
}

const keyOf = (heading: string, nth: number) => `${heading}#${nth}`;
const withHeading = (notes: readonly Note[], heading: string) =>
  notes.filter((one) => one.heading === heading).length;

export function wallOf(body: string): Wall {
  const notes = notesOf(body);
  const among = amongOf(notes);
  const hung = notes.map((note, at) => {
    const nth = withHeading(notes.slice(0, at), note.heading);
    return { note, among: among[at], nth, key: keyOf(note.heading, nth) };
  });
  return { intro: introOf(body), notes, hung: hung.reverse() };
}

/** The change that takes one to the place of another, or null when there is nowhere to take it. */
export function carried(hung: readonly Hung[], from: number, to: number): Change | null {
  if (from === to || to < 0 || to >= hung.length) return null;
  return ordered(
    shifted(hung, from, to)
      .map(({ note }) => note)
      .reverse(),
  );
}

/** A new idea, empty and dated now, and the key it will hang by. */
export function born(
  body: string,
  notes: readonly Note[],
): { readonly key: string; readonly change: Change } {
  const heading = bornHeading(body, new Date());
  return {
    key: keyOf(heading, withHeading(notes, heading)),
    change: added({ heading, text: "" }),
  };
}

/** The change of leaving an idea with these words, or null when there is none. A new one left empty goes. */
export function left({ note, among }: Hung, text: string, isNew: boolean): Change | null {
  if (isNew && !text) return dropped(note, among);
  return text === note.text ? null : rewritten(note, text, among);
}
