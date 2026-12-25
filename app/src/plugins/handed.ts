import type { OpenPlugin } from "../api/pluginOpened";
import { createsOf, DIAGRAMS_PLUGIN, isMermaid, isTistysDiagram } from "./host";
import { type Official, wentNow } from "./went";

let guides: ReadonlySet<string> = new Set();

export const guideFiles = (files: Iterable<string>) => {
  guides = new Set(files);
};

/** Whether Tisty draws the diagrams of a document by itself: only of its guide. Any other gives them to a plugin, or shows their code. */
export const tistyDraws = (file?: string): boolean => file !== undefined && guides.has(file);

/** Whether a fence left as its code was meant to be drawn, which the person is told. */
export const meantDrawn = (
  language: string,
  drawers: ReadonlyMap<string, unknown>,
  went: readonly Official[] = wentNow(),
): boolean => drawers.has(language) || (isMermaid(language) && !went.includes(DIAGRAMS_PLUGIN));

/** Whether a new diagram may be asked for: its plugin brings it, and with it goes. */
export const makesDiagrams = (plugins: readonly OpenPlugin[]): boolean =>
  createsOf(plugins).some(isTistysDiagram);
