import type { OpenPlugin } from "/src/api/pluginOpened";

const { platform } = await import("tisty-platform");
// The page of the plugin is served with the bench, before anything of the window asks where plugins live.
Object.assign(platform.abilities, { schemeOrigin: () => `${location.origin}/plugin` });

const { setOpen } = await import("/src/plugins/host.ts");

/** Who draws the diagrams of a page: a plugin, as Diagrams does; Tisty, only on its guide; or nobody, and they are code. */
export type Draws = "plugin" | "tisty" | "nobody";

const DRAWER = {
  id: "drawer",
  name: "Drawer",
  granted: ["ui.blocks"],
  lentEverywhere: true,
  drawsMermaid: true,
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [{ language: "mermaid", title: "Diagram", entry: "block.html", picture: "picture.html" }],
  },
} as unknown as OpenPlugin;

let draws: Draws = "plugin";
setOpen([DRAWER]);

export const drawnBy = (who: Draws) => {
  if (who === draws) return;
  draws = who;
  setOpen(who === "plugin" ? [DRAWER] : []);
};

export const tistyDrawsIt = () => draws === "tisty";

const PATIENCE_MS = 10_000;

/** Settles once every block of the plugin shows its picture, so no case meets one still empty. */
export const pictured = async (page: () => Document | null | undefined) => {
  const until = Date.now() + PATIENCE_MS;
  while (page()?.querySelector("figure.plugin-block:not(.drawn)")) {
    if (Date.now() > until) throw new Error("the plugin of the bench never drew a diagram");
    await new Promise((done) => setTimeout(done, 20));
  }
};
