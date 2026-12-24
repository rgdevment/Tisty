import type { DocRead, DocWritten, TistyMethods } from "tisty-api";
import { call, Refused } from "../../sdk/bridge.ts";
import type { Note } from "../core/board.ts";

type Move = TistyMethods["docs.moveEntry"];
export type To = Pick<Move["args"], "kind" | "to">;
export type Moved = Move["value"];

export const readSheet = (id: string): Promise<DocRead> => call("docs.get", { id });

export const writeSheet = (id: string, print: string, text: string): Promise<DocWritten> =>
  call("docs.update", { id, print, text });

/** Leaves with Tisty what is not written yet, or nothing when it all is. */
export const holdWords = (text: string | null): void =>
  void call("sheet.hold", { text }).catch(() => undefined);

export const moveIdea = (doc: string, print: string, note: Note, to: To): Promise<Moved> =>
  call("docs.moveEntry", { doc, heading: note.heading, text: note.text, print, ...to });

/** Takes the mark off an idea. One that another computer took off first is as good as taken off here. */
export async function unmark(doc: string, { heading, text }: Note): Promise<void> {
  try {
    await call("docs.unflag", { doc, heading, text });
  } catch (why) {
    if (!(why instanceof Refused) || why.why !== "missing") throw why;
  }
}

export async function addIdea(text: string, title: string): Promise<void> {
  await call("docs.addEntry", { kind: "ideas", text, title });
}
