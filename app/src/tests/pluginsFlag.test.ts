import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import { adopt } from "../locales";

const loaded = async (plugins: boolean, community = plugins) => {
  vi.resetModules();
  vi.doMock("../featureFlags", async (real) => ({
    ...(await real<typeof import("../featureFlags")>()),
    PICK_UP_AND_RELAY: false,
    PHONE_JOINING: false,
    PLUGINS: plugins,
    COMMUNITY_PLUGINS: community,
  }));
  const pages = await import("../settingsPages");
  const rows = await import("../settingsRows");
  const { seeWays } = await import("../plugins/sheets");
  return { ...pages, ...rows, seeWays };
};

const scribe: OpenPlugin = {
  id: "scribe",
  name: "Scribe",
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [],
    sheets: [{ kind: "diary", entry: "sheet.html", layout: "days", menu: [] }],
  },
  granted: ["ui.sheets-others"],
};

vi.mock("../api/pluginSheets", () => ({
  pluginSheetWays: async () => [
    { kind: "diary", plugin: "scribe", plain: false, others: [], fresh: [] },
  ],
  pluginSheetTold: async () => undefined,
}));

beforeEach(() => adopt("en"));

afterEach(() => vi.doUnmock("../featureFlags"));

describe("the plugins page behind its flag", () => {
  it("is out of the tabs, the groups and the searches while the flag is off", async () => {
    const { TABS, GROUPS, shown, found, offered } = await loaded(false);

    expect(shown("plugins")).toBe(false);
    expect(offered("pluginsCommunity")).toBe(false);
    expect(offered("pluginsOfficial")).toBe(false);
    expect(TABS).not.toContain("plugins");
    expect(GROUPS.flatMap((one) => one.pages)).not.toContain("plugins");
    expect(found("community").map((one) => one.id)).not.toContain("pluginsCommunity");
    expect(found("install from a folder")).toEqual([]);
  });

  it("is in the tabs, the groups and the searches once the flag is on", async () => {
    const { TABS, GROUPS, shown, found } = await loaded(true);

    expect(shown("plugins")).toBe(true);
    expect(TABS).toContain("plugins");
    expect(GROUPS.find((one) => one.pages.includes("plugins"))?.label).toBe("tabData");
    expect(found("community").map((one) => one.id)).toContain("pluginsCommunity");
    expect(found("install it from its folder").map((one) => one.id)).toContain("pluginsAdd");
  });

  it("keeps what is Tisty's own and leaves out adding others while community plugins are off", async () => {
    const { shown, found, offered } = await loaded(true, false);

    expect(shown("plugins")).toBe(true);
    expect(offered("pluginsOfficial")).toBe(true);
    expect(offered("pluginsCommunity")).toBe(false);
    expect(offered("pluginsAdd")).toBe(false);
    expect(found("community").map((one) => one.id)).not.toContain("pluginsCommunity");
    expect(found("install it from its folder")).toEqual([]);
  });

  it("finds the card of the sheets only while a plugin opens one, as the page draws it", async () => {
    const { found, seeWays } = await loaded(true);
    const ids = () => found("markdown").map((one) => one.id);
    expect(ids()).not.toContain("pluginSheets");

    await seeWays([scribe]);
    expect(ids()).toContain("pluginSheets");

    await seeWays([]);
    expect(ids()).not.toContain("pluginSheets");
  });

  it("leaves every other page where it was", async () => {
    const off = await loaded(false);
    const on = await loaded(true);

    expect(on.TABS.filter((one) => one !== "plugins")).toEqual(off.TABS);
    expect(on.GROUPS.flatMap((one) => one.pages).filter((one) => one !== "plugins")).toEqual(
      off.GROUPS.flatMap((one) => one.pages),
    );
  });
});
