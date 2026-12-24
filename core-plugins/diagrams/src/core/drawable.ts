export const LONGEST_SOURCE = 32 * 1024;
// Laying out runs on the page's own thread, and a short fence can still name thousands of links.
const MOST_PARTS = 1_000;

const partsIn = (source: string): number =>
  source.split("\n").length + (source.match(/--|==|-\.|->/g)?.length ?? 0);

/** Whether the words are some, and few enough to lay out without holding the page still. */
export const isDrawable = (source: string): boolean =>
  source.trim() !== "" && source.length <= LONGEST_SOURCE && partsIn(source) <= MOST_PARTS;
