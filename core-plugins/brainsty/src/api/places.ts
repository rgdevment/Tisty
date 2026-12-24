import type { UiCopyArgs, UiOpenArgs } from "tisty-api";
import { call, unminded } from "../../sdk/bridge.ts";
import type { Neuron } from "../core/network.ts";

// A tag shows the tasks that carry it, and a file opens only from its card.
const placeOf = ({ id, kind, title }: Neuron): UiOpenArgs | null => {
  if (kind === "doc" || kind === "page") return { kind: "doc", id };
  if (kind === "task") return { kind: "task", id };
  return kind === "tag" ? { kind: "tag", id: title } : null;
};

export function openThere(one: Neuron): void {
  const place = placeOf(one);
  if (place) unminded(call("ui.open", place));
}

export const leave = (): void => unminded(call("ui.leave", {}));

// Refused when Tisty said no, so the card of a file says it was not opened.
export async function openFile(id: string): Promise<void> {
  await call("ui.open", { kind: "file", id });
}

export async function showInFolder(id: string): Promise<void> {
  await call("ui.open", { kind: "file", id, inFolder: true });
}

// The link of the task or the document itself, which only Tisty puts on the clipboard.
export async function copyLink({ id, kind }: Neuron): Promise<void> {
  const asked: UiCopyArgs = kind === "task" ? { task: id } : { doc: id };
  await call("ui.copy", asked);
}
