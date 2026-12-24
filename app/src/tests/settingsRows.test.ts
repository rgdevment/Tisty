import { beforeEach, describe, expect, it, vi } from "vitest";

const material = vi.hoisted(() => ({ here: false }));
vi.mock("../backing", () => ({ materialHere: () => material.here }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));

import { COMMUNITY_PLUGINS, PICK_UP_AND_RELAY, PLUGINS } from "../featureFlags";
import { adopt, t } from "../locales";
import { found, landedOn, offered, ROW_IDS, ROWS, settingAt, shelfOffered } from "../settingsRows";
import { chooseLook, OFFERED } from "../windowLook";

beforeEach(() => {
  material.here = false;
  adopt("es");
});

describe("searching a setting", () => {
  it("matches a title, a description or a keyword, accents or not, in the language spoken", () => {
    expect(found("idioma").map((hit) => hit.id)).toEqual(["tongue", "greet"]);
    expect(found("atajo").map((hit) => hit.id)).toEqual(["quick", "idea"]);
    expect(found("teclado").map((hit) => hit.id)).toEqual(["quick", "idea"]);
    expect(found("RESPALDO").map((hit) => hit.id)).toContain("backup");
    expect(found("sincronizacion").map((hit) => hit.id)).toContain("syncOff");
    adopt("en");
    expect(found("language").map((hit) => hit.id)).toEqual(["tongue", "greet"]);
    expect(found("idioma")).toEqual([]);
  });

  it("asks every word to turn up, in any order", () => {
    expect(found("rápida idea").map((hit) => hit.id)).toEqual(["idea"]);
    expect(found("idea zzz")).toEqual([]);
  });

  it("names each result and the page that holds it, in the order of the bar", () => {
    const hits = found("equipos");
    expect(hits.map((hit) => [hit.title, hit.page])).toContainEqual([
      "Tus equipos",
      "Sincronización",
    ]);
    const pages = hits.map((hit) => hit.row.page);
    expect(pages.indexOf("sync")).toBeLessThan(pages.indexOf("security"));
  });

  it("finds the signature rows by the mark's name or by the «by an agent» wording, in both languages", () => {
    const signed = ["creditRows", "creditInside"];
    const idsFor = (asked: string) => found(asked).map((hit) => hit.id);
    expect(idsFor("rombo")).toEqual(expect.arrayContaining(signed));
    expect(idsFor("por un agente")).toEqual(expect.arrayContaining(signed));
    adopt("en");
    expect(idsFor("diamond")).toEqual(expect.arrayContaining(signed));
    expect(idsFor("by an agent")).toEqual(expect.arrayContaining(signed));
  });

  it("finds the transparency row only where the system has a material to lay", () => {
    const idsFor = (asked: string) => found(asked).map((hit) => hit.id);
    expect(idsFor(t("translucent"))).not.toContain("translucent");

    material.here = true;

    expect(idsFor(t("translucent"))).toContain("translucent");
  });

  it("finds neither the tone nor transparency while Classic is chosen", async () => {
    material.here = true;
    const both = ["windowTone", "translucent"] as const;
    const hits = () => both.filter((id) => found(t(ROWS[id].title)).some((hit) => hit.id === id));
    expect(hits()).toEqual(both);

    await chooseLook("classic");
    expect(hits()).toEqual([]);
    expect(both.map((id) => offered(id))).toEqual([false, false]);

    await chooseLook("harmony");
    expect(hits()).toEqual(both);
  });

  it("finds nothing in an empty box", () => {
    expect(found("   ")).toEqual([]);
  });

  it("suggests words that do find something, in both languages", () => {
    for (const tongue of ["es", "en"] as const) {
      adopt(tongue);
      const suggested = [...t("findNone").matchAll(/«([^»]+)»/g)].map((one) => one[1] ?? "");
      expect(suggested).toHaveLength(3);
      for (const word of suggested) expect(found(word).length).toBeGreaterThan(0);
    }
  });
});

describe("the rows", () => {
  it("each carry a title that exists in both languages", () => {
    for (const tongue of ["es", "en"] as const) {
      adopt(tongue);
      for (const id of ROW_IDS) expect(t(ROWS[id].title)).not.toBe("");
    }
  });

  it("mark where a landing finds them", () => {
    expect(settingAt("alias")).toEqual({ id: "setting-alias", "data-setting": "alias" });
  });

  it("land on a page, its tab and its row", () => {
    expect(landedOn({ page: "agents", shelf: "wired", row: "wired" })).toEqual({
      named: "keeping",
      tab: "agents",
      shelf: "wired",
      row: "wired",
      landedAt: expect.any(Number),
    });
  });

  it("offer every row, except the sheets with none to choose, the types of document with none declared, transparency with no material, and relay, the plugins page, its two rows for community plugins, the diary's card and the folder shelf while their flags are off", () => {
    for (const id of ROW_IDS) {
      const { page, shelf } = ROWS[id];
      const expected =
        id === "relay"
          ? PICK_UP_AND_RELAY
          : id === "pluginSheets" || id === "docTypes" || id === "translucent"
            ? false
            : id === "rightBar"
              ? OFFERED.rightBar
              : id === "pluginsCommunity" || id === "pluginsAdd"
                ? COMMUNITY_PLUGINS
                : page === "plugins" || id === "diaryReach"
                  ? PLUGINS
                  : shelf === undefined || shelfOffered(shelf);
      expect(offered(id)).toBe(expected);
    }
  });
});
