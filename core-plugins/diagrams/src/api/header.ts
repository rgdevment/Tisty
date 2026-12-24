import type { UiSetItemsArgs } from "tisty-api";
import { call, Refused } from "../../sdk/bridge.ts";

// Tisty takes so many of these in a while, and refuses the rest.
const AGAIN_MS = 1_000;

// Each has its button in the manifest, by its name in lowercase.
const KINDS = ["mindmap", "erDiagram", "flowchart", "classDiagram", "other"] as const;

export interface Header {
  readonly kind: (typeof KINDS)[number];
  readonly canSave: boolean;
}

const itemsOf = ({ kind, canSave }: Header): UiSetItemsArgs["items"] => [
  ...KINDS.map((one) => ({
    kind: "bar" as const,
    id: `kind-${one.toLowerCase()}`,
    active: one === kind,
  })),
  { kind: "bar", id: "save", disabled: !canSave },
];

/** Tells Tisty how the buttons of the window's header stand, until it takes them or the one given back is called. */
export function tellHeader(header: Header): () => void {
  const items = itemsOf(header);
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
