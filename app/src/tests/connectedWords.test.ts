import en from "@locales/en/app/connected.json";
import es from "@locales/es/app/connected.json";
import { beforeEach, describe, expect, it } from "vitest";
import { adopt, fill, t } from "../locales";

const connectedEn: Record<string, string> = en;
const connectedEs: Record<string, string> = es;

const REPO = /repositor(?:io|y)|\brepos?\b/i;

const everyText = import.meta.glob<Record<string, string>>(
  ["@locales/en/app/*.json", "@locales/es/app/*.json"],
  { eager: true, import: "default" },
);

const hookKeys = () =>
  Object.values(everyText)
    .flatMap((group) => Object.entries(group))
    .filter(([key]) => /^(?:hooks|join|extras|mendHooks|wired|tistySkillsHooks)\w*$/.test(key))
    .map(([key, said]) => ({ key, said }));

beforeEach(() => adopt("en"));

describe("the words of the connected row", () => {
  it("has the same keys in English and in Spanish, none empty", () => {
    expect(Object.keys(connectedEs)).toEqual(Object.keys(connectedEn));
    for (const side of [connectedEn, connectedEs]) {
      for (const [key, said] of Object.entries(side)) {
        expect(said.trim().length, key).toBeGreaterThan(0);
      }
    }
  });

  it("never says repository in English or Spanish", () => {
    for (const side of [connectedEn, connectedEs]) {
      for (const [key, said] of Object.entries(side)) {
        expect(said, key).not.toMatch(REPO);
      }
    }
  });

  it("never says repository in any text of the hooks in the catalogue", () => {
    const all = hookKeys();
    expect(all.length).toBeGreaterThan(20);
    for (const { key, said } of all) {
      expect(said, key).not.toMatch(REPO);
    }
  });

  it("reads each word in the language adopted", () => {
    expect(t("wiredNeverRan")).toBe("No sessions yet");
    expect(fill("wiredRan", "10:00")).toBe("Last used: 10:00");
    expect(t("wiredUpdate")).toBe("Update");
    adopt("es");
    expect(t("wiredNeverRan")).toBe("Aún sin sesiones");
    expect(fill("wiredRan", "10:00")).toBe("Último uso: 10:00");
    expect(t("wiredUpdate")).toBe("Actualizar");
  });

  it("says the hooks paused in Door in both languages, for the row and for the card", () => {
    expect(t("wiredHooksPausedAll")).toBe("Paused for every agent in Door");
    expect(t("tistySkillsHooksMuted")).toBe("Paused in Door");
    adopt("es");
    expect(t("wiredHooksPausedAll")).toBe("En pausa para todos los agentes en Puerta");
    expect(t("tistySkillsHooksMuted")).toBe("En pausa en Puerta");
  });

  it("says no session yet in neutral words, never as a warning", () => {
    for (const side of [connectedEn, connectedEs]) {
      expect(side.wiredNeverRan).not.toMatch(/nunca|never/i);
    }
  });

  it("says the parts once, in one paragraph that names the three", () => {
    expect(t("wiredPartsWhat")).toMatch(/Listening.*Hooks.*Skills/);
    adopt("es");
    expect(t("wiredPartsWhat")).toMatch(/Escucha.*Hooks.*Skills/);
  });

  it("says the skills of an agent and who else reads them, filling the names", () => {
    expect(fill("wiredSkillsAlso", "Codex, Cursor")).toBe("Also read by Codex, Cursor");
    expect(fill("wiredSkillsAlsoMore", "A, B, C", "2")).toBe("Also read by A, B, C and 2 more");
    expect(t("wiredSkillsAllOn")).toBe("On for every agent");
    expect(t("wiredSkillsAllOff")).toBe("Off for every agent");
    adopt("es");
    expect(fill("wiredSkillsAlsoMore", "A, B, C", "2")).toBe("También la leen A, B, C y 2 más");
    expect(t("wiredSkillsAllOn")).toBe("Encendidas para todos los agentes");
  });

  it("says each need of an agent in the card, with no placeholder left", () => {
    const needs = [
      "ownNeedAstray",
      "ownNeedTwoServers",
      "ownNeedHooksTwice",
      "ownNeedHooksStray",
      "ownNeedHooksLeft",
      "ownNeedHooksNewest",
      "ownNeedApprove",
    ] as const;
    for (const key of needs) {
      expect(t(key).length, key).toBeGreaterThan(10);
      expect(t(key), key).not.toContain("{");
    }
    expect(fill("ownNeedLine", "Codex", t("ownNeedApprove"))).toBe(
      "Codex: approve its hooks in Codex with /hooks.",
    );
    expect(fill("ownHooksSome", "2", "3")).toBe("In 2 of 3 agents");
    expect(fill("ownAsksSaid", "Codex")).toBe("Needs you: Codex");
    adopt("es");
    expect(fill("ownHooksSome", "2", "3")).toBe("En 2 de 3 agentes");
    expect(fill("ownAsksSaid", "Codex")).toBe("Pide tu atención: Codex");
  });

  it("no longer carries the words of the old row", () => {
    const gone = ["wiredComplete", "wiredDetail", "wiredPaused", "wiredHooksWhat", "wiredSkills"];
    for (const key of gone) expect(key in connectedEn, key).toBe(false);
  });

  it("names the connected state Connected to Tisty", () => {
    expect(t("wiringOn")).toBe("Connected to Tisty");
    adopt("es");
    expect(t("wiringOn")).toBe("Conectado con Tisty");
  });
});
