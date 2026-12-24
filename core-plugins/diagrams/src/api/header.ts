import type { UiSetItemsArgs } from "tisty-api";
import { call, Refused } from "../../sdk/bridge.ts";

// Tisty takes so many of these in a while, and refuses the rest.
const AGAIN_MS = 1_000;

/** Tells Tisty how the buttons of the window's header stand, until it takes them or the one given back is called. */
export function tellHeader(items: UiSetItemsArgs["items"]): () => void {
  let current = true;
  let again: ReturnType<typeof setTimeout> | undefined;
  const tell = () =>
    void call("ui.setItems", { items }).catch((error: unknown) => {
      if (current && error instanceof Refused && error.why === "busy")
        again = setTimeout(tell, AGAIN_MS);
    });
  tell();
  return () => {
    current = false;
    clearTimeout(again);
  };
}
