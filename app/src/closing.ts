import { invoke } from "@tauri-apps/api/core";
import type { Task } from "./core";
import { settled } from "./saving";

/** A document that would leave the library with the task being closed. */
export interface Leaving {
  task: string;
  file: string;
  title: string;
}

/** Answers with the files to keep in the library, or null when the person cancels. */
export type Asker = (leaving: Leaving[]) => Promise<string[] | null>;

let asker: Asker | null = null;

export const askWith = (one: Asker | null): void => {
  asker = one;
};

interface Waiting {
  id: string;
  answer: (staying: string[] | null) => void;
  fail: (problem: unknown) => void;
}

// One question at a time: a second asked while the first shows waits for its answer.
let line: Promise<unknown> = Promise.resolve();
const inTurn = (leaving: Leaving[], one: Asker): Promise<string[] | null> => {
  const turn = line.then(() => one(leaving));
  line = turn.catch(() => {});
  return turn;
};

const batches: Record<"done" | "dropped", Waiting[]> = { done: [], dropped: [] };

// Closings that arrive in the same turn, as a whole board closing at once, are asked once.
const asked = async (drop: boolean, waiting: Waiting[]): Promise<void> => {
  try {
    const raw = await invoke<unknown>("docs_leaving", {
      ids: waiting.map((one) => one.id),
      drop,
    });
    // A window without the answer, as a test's stand-in, asks nothing.
    const leaving: Leaving[] = Array.isArray(raw) ? raw : [];
    // With no one to ask, nothing is taken from the library.
    const staying = !leaving.length
      ? []
      : asker
        ? await inTurn(leaving, asker)
        : leaving.map((doc) => doc.file);
    for (const one of waiting) {
      if (staying === null) one.answer(null);
      else {
        const its = new Set(leaving.filter((doc) => doc.task === one.id).map((doc) => doc.file));
        one.answer(staying.filter((file) => its.has(file)));
      }
    }
  } catch (problem) {
    for (const one of waiting) one.fail(problem);
  }
};

/** The documents of this task that stay in the library, or null when the closing is called off. */
export const stayingFor = (id: string, drop: boolean): Promise<string[] | null> =>
  new Promise((answer, fail) => {
    const batch = batches[drop ? "dropped" : "done"];
    batch.push({ id, answer, fail });
    if (batch.length > 1) return;
    setTimeout(() => {
      const waiting = batch.splice(0);
      void asked(drop, waiting);
    }, 0);
  });

export const docBackToLibrary = (doc: string): Promise<void> =>
  invoke("doc_back_to_library", { doc });
export const docWithTaskAgreed = (doc: string): Promise<void> =>
  invoke("doc_with_task_agreed", { doc });

/// Called off by the person, the task comes back as it was, still open.
export const closed = async (
  id: string,
  drop: boolean,
  closing: (staying: string[]) => Promise<Task>,
): Promise<Task> => {
  await settled();
  const staying = await stayingFor(id, drop);
  return staying === null ? invoke<Task>("task_of", { id }) : closing(staying);
};
