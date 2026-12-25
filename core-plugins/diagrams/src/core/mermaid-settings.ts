import { LONGEST_SOURCE } from "./drawable.ts";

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

export const mermaidSettings = (dark: boolean, font: string) => ({
  startOnLoad: false,
  securityLevel: "strict",
  suppressErrorRendering: true,
  maxTextSize: LONGEST_SOURCE,
  theme: dark ? "dark" : "default",
  darkMode: dark,
  themeVariables: dark ? darkPie : lightPie,
  htmlLabels: false,
  fontFamily: font,
  flowchart: { htmlLabels: false },
  // A picture that holds HTML is turned away where only the picture is shown, as in an earlier version.
  journey: { textPlacement: "tspan" },
  // Written that way, Mermaid paints a step's name white and a section's in the colour of its box.
  themeCSS: `text.task tspan, text.journey-section, text.journey-section tspan { fill: ${dark ? "#ccc" : "#333"}; }`,
  gantt,
});
