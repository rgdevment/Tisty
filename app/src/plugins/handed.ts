import type { OpenPlugin } from "../api/pluginOpened";
import { PLUGINS } from "../featureFlags";
import { blocksOf, createsOf, isTistysDiagram, MERMAID, openPlugins } from "./host";

// Whether Tisty makes diagrams, opens their window and puts their buttons.
export const tistyDrawsMermaid = (): boolean => !PLUGINS;

let guides: ReadonlySet<string> = new Set();

export const guideFiles = (files: Iterable<string>) => {
  guides = new Set(files);
};

// Everyone who draws a `mermaid` fence asks here. With no plugin to draw it, only what Tisty wrote is drawn.
export const drawsMermaid = (file?: string, plugins = openPlugins()): boolean =>
  !PLUGINS ||
  (file !== undefined && guides.has(file)) ||
  blocksOf(plugins).some(({ item }) => item.language === MERMAID);

// What a plugin brings goes with it: with the fence handed over and nobody to take it, none is made.
export const makesDiagrams = (
  plugins: readonly OpenPlugin[],
  own: boolean = tistyDrawsMermaid(),
): boolean => own || createsOf(plugins).some(isTistysDiagram);
