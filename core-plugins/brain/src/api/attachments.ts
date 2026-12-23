import { ask } from "../bridge";

export const convertFileSrc = (at: string): string => at;

export const opened = (reference: string): Promise<void> =>
  ask("ui.open", { kind: "file", id: reference });

export const shownInFolder = (reference: string): Promise<void> =>
  ask("ui.open", { kind: "file", id: reference, inFolder: true });
