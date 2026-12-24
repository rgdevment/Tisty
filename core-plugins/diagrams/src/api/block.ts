import type { BlockSaid } from "tisty-api";
import { call, Refused, unminded } from "../../sdk/bridge.ts";

/** What the document says in the block, and what Tisty lets this page do with it. */
export const readBlock = (): Promise<BlockSaid> => call("block.get", {});

/** Writes the block back to its document, or tells that it changed there meanwhile, or that Tisty already said over this page why it could not. */
export async function writeBlock(source: string): Promise<"written" | "changed" | "told"> {
  try {
    await call("block.update", { source });
    return "written";
  } catch (error) {
    if (error instanceof Refused && error.why === "changed") return "changed";
    if (error instanceof Refused && error.why === "failed") return "told";
    throw error;
  }
}

/** Asks the person for the change, where only their yes writes it: the answer comes as `block.decided`. */
export async function proposeBlock(source: string): Promise<void> {
  await call("block.propose", { source });
}

/** Tells what is not written yet, or null, so Tisty asks before the window closes over it. */
export async function holdBlock(source: string | null): Promise<void> {
  await call("block.hold", { source });
}

export async function fitHeight(height: number): Promise<void> {
  await call("block.resize", { height });
}

export const openWindow = (): void => unminded(call("block.open", {}));

/** Tisty answers a press as it does on its own drawings, so the page tells it and does nothing itself. */
export const tellPress = (clicks: 1 | 2): void => unminded(call("block.open", { clicks }));

/** The drawing on the page, for Tisty to show large, or null when the words draw none. */
export async function tellDrawing(svg: string | null): Promise<void> {
  await call("block.setDrawing", { svg }).catch(() => undefined);
}
