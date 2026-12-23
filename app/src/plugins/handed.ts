import type { OpenPlugin } from "../api/pluginOpened";
import { PLUGINS } from "../featureFlags";
import { createsOf, isTistysDiagram, pluginsComing } from "./host";

// Tisty always shows a diagram; this is whether it also makes them, opens their window and puts their buttons.
export const tistyDrawsMermaid = (): boolean => !PLUGINS;

// A plugin may take them as soon as the window hears which are open, and Mermaid is heavy to load for nothing.
export const diagramsWait = (): boolean => !tistyDrawsMermaid() && pluginsComing();

// What a plugin brings goes with it: with the fence handed over and nobody to take it, none is made.
export const makesDiagrams = (
  plugins: readonly OpenPlugin[],
  own: boolean = tistyDrawsMermaid(),
): boolean => own || createsOf(plugins).some(isTistysDiagram);
