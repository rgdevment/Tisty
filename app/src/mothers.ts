import { invoke } from "@tauri-apps/api/core";

export interface WithTask {
  id: string;
  title: string;
  open: boolean;
  /// Its line came after its task last closed, so it stays until the next closing.
  waits: boolean;
}

declare module "./core" {
  interface Filed {
    withTask?: WithTask | null;
    namesTask?: boolean;
    /// Away because its task, or the task of the document it is a page of, is closed.
    goneWithTask?: boolean;
  }
}

export interface Mother {
  id: string;
  title: string;
  holds?: string;
}

export const mothersOffered = (doc: string): Promise<Mother[]> =>
  invoke("mothers_offered", { doc });
export const docsWithTask = (id: string): Promise<string[]> => invoke("docs_with_task", { id });
