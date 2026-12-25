import { AGENTS_ICON } from "./agentsSync";

/** The icon of each of Tisty's own plugins, by its id: wherever one is shown, it is known by the same. */
export const OFFICIAL_ICONS = {
  diary: "book-heart",
  ideas: "idea",
  brainsty: "network",
  diagrams: "shapes",
  agents: AGENTS_ICON,
} as const;
