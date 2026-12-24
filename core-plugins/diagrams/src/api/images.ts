import { call } from "../../sdk/bridge.ts";
import type { ImageKind } from "../core/ways.ts";

/** Saves a drawing where the person chooses, and tells whether they did. Tisty names it after its document. */
export async function saveImage(kind: ImageKind, svg: string): Promise<boolean> {
  const { answer } = await call("ui.save", { kind, text: svg });
  return answer === "done";
}

export async function copyImage(svg: string): Promise<void> {
  await call("ui.copy", { png: svg });
}

export async function copyText(text: string): Promise<void> {
  await call("ui.copy", { text });
}
