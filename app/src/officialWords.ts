import type { Word } from "./locales";
import type { OFFICIAL_ICONS } from "./officialIcons";

/** What each of Tisty's own plugins is for, by its id: the welcome and Settings say the same. */
export const OFFICIAL_WHY = {
  diary: "welcomePluginDiaryWhy",
  ideas: "welcomePluginIdeasWhy",
  brainsty: "welcomePluginBrainWhy",
  diagrams: "welcomePluginDiagramsWhy",
  agents: "welcomePluginAgentsWhy",
} as const satisfies Record<keyof typeof OFFICIAL_ICONS, Word>;
