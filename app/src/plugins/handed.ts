import type { OpenPlugin } from "tisty-api";
import { PLUGINS } from "../featureFlags";
import { createFor } from "./host";

export const MERMAID = "mermaid";

// Goes with `HANDED_TO_PLUGINS` in `crates/tisty-markdown/src/diagrams.rs`, which says it to the core.
export const MERMAID_HANDED: boolean = false;

export const tistyDrawsMermaid = (): boolean => !(MERMAID_HANDED && PLUGINS);

// With the fence handed over and nobody to draw it, a new diagram would stay as its code.
export const makesDiagrams = (
  plugins: readonly OpenPlugin[],
  own: boolean = tistyDrawsMermaid(),
): boolean => own || createFor(plugins, MERMAID) !== undefined;
