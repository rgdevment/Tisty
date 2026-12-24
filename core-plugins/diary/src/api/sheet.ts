import { call } from "../../sdk/bridge.ts";

// What was written is kept whatever Tisty says to these, so a refusal is not told.
const unminded = (asked: Promise<unknown>): void => void asked.catch(() => undefined);

/** Asks Tisty to make the place of this page as tall as what it holds. */
export const fitHeight = (height: number): void => unminded(call("sheet.resize", { height }));

/** Takes the person to a page of the diary. */
export const openPage = (id: string): void => unminded(call("ui.open", { kind: "doc", id }));
