import type { MarkedIdea } from "tisty-api";
import { type Known, type Named, tasksIn } from "../core/marks.ts";
import { everyDoc, taskNamed } from "./places.ts";

export interface Pointers extends Pick<Known, "docs" | "tasks"> {
  /** The last time they were asked for, the documents did not come. */
  readonly docsFailed: boolean;
}

/** The documents and tasks that marks point at, read only for the marks there are. */
export function pointed(changed: () => void) {
  let docs: Known["docs"] = null;
  let docsFailed = false;
  let tasks: ReadonlyMap<string, Named> | null = null;
  let follows = false;
  let asked = "";

  const readDocs = async () => {
    docsFailed = false;
    try {
      docs = await everyDoc();
    } catch {
      docsFailed = true;
    }
    changed();
  };
  // One after another: a sheet may point at many, and the rest of what it asks would wait behind them.
  const readTasks = async (wanted: string) => {
    asked = wanted;
    for (const id of wanted ? wanted.split(" ") : []) {
      const named = await taskNamed(id);
      if (asked !== wanted) return;
      tasks = new Map(tasks).set(id, named);
      changed();
    }
  };

  return {
    known: (): Pointers => ({ docs, docsFailed, tasks }),
    follow(marks: readonly MarkedIdea[], mayReadTasks: boolean) {
      if (marks.length > 0 && !follows) void readDocs();
      follows = marks.length > 0;
      if (!mayReadTasks) return;
      tasks ??= new Map();
      const wanted = tasksIn(marks).join(" ");
      if (wanted !== asked) void readTasks(wanted);
    },
    /** Somebody is about to choose one of the documents. */
    wantDocs() {
      if (!follows || docsFailed) void readDocs();
      changed();
    },
  };
}
