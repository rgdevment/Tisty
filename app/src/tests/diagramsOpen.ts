import manifest from "../../../core-plugins/diagrams/manifest.json";
import type { OpenPlugin } from "../api/pluginOpened";
import type { Creating } from "../plugins/creating";

/** Diagrams as it opens, with what its manifest brings. */
export const diagramsOpen = {
  id: manifest.id,
  name: manifest.name,
  granted: manifest.permissions.map((one) => one.id),
  lentEverywhere: true,
  contributes: { commands: [], views: [], ...manifest.contributes },
} as unknown as OpenPlugin;

export const newDiagram = {
  plugin: diagramsOpen,
  item: manifest.contributes.create[0],
} as unknown as Creating;
