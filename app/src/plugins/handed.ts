import type { OpenPlugin } from "../api/pluginOpened";
import { createsOf, isDiagram, isMermaid } from "./host";

let guides: ReadonlySet<string> = new Set();

export const guideFiles = (files: Iterable<string>) => {
  guides = new Set(files);
};

/** Whether Tisty draws the diagrams of a document by itself: only of its guide. Any other gives them to a plugin, or shows their code. */
export const tistyDraws = (file?: string): boolean => file !== undefined && guides.has(file);

/** Whether a fence that leaves as its code is told to the person: a diagram always is, whoever is off. */
export const meantDrawn = (language: string, drawers: ReadonlyMap<string, unknown>): boolean =>
  drawers.has(language) || isMermaid(language);

/** Whether a new diagram may be asked for: the plugin that draws them brings it, and with it goes. */
export const makesDiagrams = (plugins: readonly OpenPlugin[]): boolean =>
  createsOf(plugins).some(isDiagram);
