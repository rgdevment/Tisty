import { PALETTES, pictureOf, svgOf } from "./studio/read";

// What the plugin asks of Mermaid, which Tisty brings and lends: the package carries no copy of its own.
interface Mermaid {
  initialize(settings: object): void;
  render(named: string, source: string): Promise<{ svg: string }>;
}
const LENT = "@uses/mermaid@12/library.js";

const AT_MOST = 32 * 1024;
// Laying out runs on the page's own thread, and a short fence can still name thousands of links.
const MOST_PARTS = 1_000;

let loading: Promise<Mermaid> | null = null;
let turns: Promise<unknown> = Promise.resolve();
let made = 0;

const parts = (source: string) =>
  source.split("\n").length + (source.match(/--|==|-\.|->/g)?.length ?? 0);

export const fontNow = () => getComputedStyle(document.body).fontFamily || "sans-serif";

const OWN_WORDS = 13;
const MERMAID_WORDS = 16;

// A drawing is never shrunk to its room, so its words read as the page's; what does not fit scrolls.
export const readable = (svg: string, words: number): string => {
  const opening = svg.match(/^<svg\b[^>]*>/)?.[0];
  if (!opening) return svg;
  const wide = Number(opening.match(/\bviewBox="[-+\d.eE]+[\s,]+[-+\d.eE]+[\s,]+([+\d.eE]+)/)?.[1]);
  if (!(wide > 0)) return svg;
  const em = Math.round((wide / words) * 100) / 100;
  const own = opening
    .replace(/\sstyle="[^"]*"/, "")
    .replace(/^<svg\b/, `<svg style="--diagram-wide:${em}em"`);
  return own + svg.slice(opening.length);
};

// Mermaid darkens a pie's slices from its own dark greys, so on a dark sheet they would all read as one.
const DARK_PIE = [
  "#7cb4ff",
  "#ffb066",
  "#6fd6a0",
  "#ff8fa3",
  "#b9a2ff",
  "#f2d05e",
  "#5fd3e0",
  "#f5a3cf",
  "#a8d46b",
  "#d9a98a",
  "#95a6ff",
  "#e09cf0",
];

// Mermaid's light pie and bars start from near-white pastels, so on white paper they fade into the sheet.
const LIGHT_PIE = [
  "#2f6fd6",
  "#c25410",
  "#1d8556",
  "#c93558",
  "#7052d1",
  "#a06600",
  "#11798c",
  "#b23f88",
  "#4f7f14",
  "#99593a",
  "#4859cc",
  "#9441b3",
];

const painted = (palette: readonly string[], words: string, ground: string) => ({
  ...Object.fromEntries(palette.map((color, at) => [`pie${at + 1}`, color])),
  pieSectionTextColor: words,
  pieStrokeColor: ground,
  pieOuterStrokeColor: ground,
  xyChart: { plotColorPalette: palette.join(","), dataLabelColor: words },
});

const darkPie = painted(DARK_PIE, "#141416", "#232326");
// Mermaid lays slices at 70 % over the sheet; on white that would wash out the colour its white words are measured against.
// The ring around the pie goes, so a page with a coloured ground does not frame it in white.
const lightPie = {
  ...painted(LIGHT_PIE, "#ffffff", "#ffffff"),
  pieOpacity: "1",
  pieOuterStrokeWidth: "0",
};

// Mermaid sizes a Gantt to the whole window; this fills the page's 740px column at sixteen units for an em of 15px.
const GANTT_WIDE = 784;

const gantt = { useWidth: GANTT_WIDE, fontSize: 13, sectionFontSize: 13, axisFormat: "%m-%d" };

const settings = (dark: boolean) => ({
  startOnLoad: false,
  securityLevel: "strict",
  suppressErrorRendering: true,
  maxTextSize: AT_MOST,
  theme: dark ? "dark" : "default",
  darkMode: dark,
  themeVariables: dark ? darkPie : lightPie,
  htmlLabels: false,
  fontFamily: fontNow(),
  flowchart: { htmlLabels: false },
  gantt,
});

const mermaidNow = (): Promise<Mermaid> => {
  const address = new URL(LENT, document.baseURI).href;
  loading ??= import(/* @vite-ignore */ address)
    .then((one: { default: Mermaid }) => one.default)
    .catch((error: unknown) => {
      loading = null;
      throw error;
    });
  return loading;
};

// The kinds it lets you work on by hand are drawn as its window draws them, with their places and their margin. One it
// cannot draw goes to Mermaid, as any other kind.
const ownDrawing = (source: string, dark: boolean, named: string): string | null => {
  try {
    const picture = pictureOf(source);
    if (!picture) return null;
    const svg = svgOf(picture, PALETTES[dark ? "dark" : "light"], null, fontNow(), `${named}-`);
    return readable(svg.replace(/^<svg\b/, '<svg data-margined=""'), OWN_WORDS);
  } catch {
    return null;
  }
};

const drawnNow = async (source: string, dark: boolean): Promise<string | null> => {
  made += 1;
  const named = `diagram-${made}`;
  const own = ownDrawing(source, dark, named);
  if (own) return own;
  const mermaid = await mermaidNow();
  mermaid.initialize(settings(dark));
  return readable((await mermaid.render(named, source)).svg, MERMAID_WORDS);
};

/** The diagram as SVG in the look asked, or null for words that draw none. Mermaid keeps one configuration, so drawings take turns. */
export const drawing = (source: string, dark: boolean): Promise<string | null> => {
  if (!source.trim() || source.length > AT_MOST || parts(source) > MOST_PARTS)
    return Promise.resolve(null);
  const turn = turns.then(() => drawnNow(source, dark)).catch(() => null);
  turns = turn;
  return turn;
};
