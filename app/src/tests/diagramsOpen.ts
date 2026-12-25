import manifest from "../../../fixtures/officials/diagrams/manifest.json";
import type { OpenPlugin } from "../api/pluginOpened";
import type { Creating } from "../plugins/creating";

const [block] = manifest.contributes.blocks;
const [create] = manifest.contributes.create;

// The sample carries one start and no window: what these tests press is added here.
const item = {
  ...create,
  starts: [
    ...create.starts,
    { id: "schema", title: "Database schema", source: "starts/schema.mmd" },
    { id: "flowchart", title: "Freeform diagram", source: "starts/flowchart.mmd" },
    { id: "classes", title: "Class diagram", source: "starts/classes.mmd" },
  ],
};

export const diagramsOpen = {
  id: manifest.id,
  name: manifest.name,
  granted: manifest.permissions.map((one) => one.id),
  lentEverywhere: true,
  contributes: {
    commands: [],
    views: [],
    blocks: [{ ...block, window: "window.html", picture: "picture.html" }],
    create: [item],
  },
} as unknown as OpenPlugin;

export const newDiagram = { plugin: diagramsOpen, item } as unknown as Creating;
