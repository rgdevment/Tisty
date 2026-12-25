import { call, unminded } from "../../sdk/bridge.ts";

export const fitHeight = (height: number): void => unminded(call("sheet.resize", { height }));

/** Takes the person to a page of the diary, where they let it. */
export const openPage = (id: string): void => unminded(call("ui.open", { kind: "doc", id }));
