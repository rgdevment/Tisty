import type { OpenPlugin } from "../api/pluginOpened";
import { PLUGINS } from "../featureFlags";
import {
  blocksOf,
  createsOf,
  DIAGRAMS_PLUGIN,
  type Hosted,
  hostedNow,
  isTistysDiagram,
  MERMAID,
  useHosted,
} from "./host";
import { type Official, useAllWent, wentNow } from "./went";

type Known = Pick<Hosted, "plugins" | "loaded">;

const drawnByOne = (plugins: readonly OpenPlugin[]) =>
  blocksOf(plugins).some(({ item }) => item.language === MERMAID);

// Whether Tisty makes diagrams, opens their window and puts their buttons: with no plugins, or in place of its own
// plugin where that one stopped, waits for an answer or cannot run. Once the person turned it off, nobody does.
export const tistyDrawsMermaid = (
  { plugins, loaded }: Known = hostedNow(),
  went: readonly Official[] = wentNow(),
): boolean =>
  !PLUGINS ||
  (loaded &&
    !went.includes(DIAGRAMS_PLUGIN) &&
    !plugins.some(({ id }) => id === DIAGRAMS_PLUGIN) &&
    !drawnByOne(plugins));

export const useTistyDrawsMermaid = (): boolean => tistyDrawsMermaid(useHosted(), useAllWent());

let guides: ReadonlySet<string> = new Set();

export const guideFiles = (files: Iterable<string>) => {
  guides = new Set(files);
};

// Everyone who draws a `mermaid` fence asks here. With nobody to draw it, only what Tisty wrote is drawn.
export const drawsMermaid = (
  file?: string,
  hosted: Known = hostedNow(),
  went: readonly Official[] = wentNow(),
): boolean =>
  tistyDrawsMermaid(hosted, went) ||
  (file !== undefined && guides.has(file)) ||
  drawnByOne(hosted.plugins);

// What a plugin brings goes with it: with the fence handed over and nobody to take it, none is made.
export const makesDiagrams = (
  plugins: readonly OpenPlugin[],
  own: boolean = tistyDrawsMermaid(),
): boolean => own || createsOf(plugins).some(isTistysDiagram);
