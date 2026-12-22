import type { OpenPlugin } from "tisty-api";
import { PLUGINS } from "../featureFlags";
import { createFor, pluginsComing } from "./host";

export const MERMAID = "mermaid";

// Goes with `HANDED_TO_PLUGINS` in `crates/tisty-markdown/src/diagrams.rs`, which says it to the core.
export const MERMAID_HANDED: boolean = false;

// Tisty always shows a diagram; this is whether it also makes them, opens their window and puts their buttons.
export const tistyDrawsMermaid = (): boolean => !(MERMAID_HANDED && PLUGINS);

// A plugin may take them as soon as the window hears which are open, and Mermaid is heavy to load for nothing.
export const diagramsWait = (): boolean => !tistyDrawsMermaid() && pluginsComing();

// What a plugin brings goes with it: with the fence handed over and nobody to take it, none is made.
export const makesDiagrams = (
  plugins: readonly OpenPlugin[],
  own: boolean = tistyDrawsMermaid(),
): boolean => own || createFor(plugins, MERMAID) !== undefined;
