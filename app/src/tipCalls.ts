import { invoke } from "@tauri-apps/api/core";

export type Calling = "slash" | "dollar" | "at" | "said";

export interface Tip {
  id: string;
  agent: string | null;
  calling: Calling;
}

export const tipDue = (): Promise<Tip | null> => invoke("tip_due");

export const tipShown = (): Promise<void> => invoke("tip_shown");

export const tipDone = (id: string, forever: boolean): Promise<void> =>
  invoke("tip_done", { id, forever });

export const tipUsed = (id: string): Promise<void> => invoke("tip_used", { id });

export const tipsAgain = (): Promise<void> => invoke("tips_again");
