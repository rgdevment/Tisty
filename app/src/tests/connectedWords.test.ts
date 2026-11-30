import { readFileSync } from "node:fs";
import { beforeEach, describe, expect, it } from "vitest";
import { connectedEn, connectedEs } from "../connectedWords";
import { adopt, fill, t } from "../locales";

const REPO = /repositor(?:io|y)|\brepos?\b/i;

const hookKeys = () => {
  const source = readFileSync("src/locales.ts", "utf8");
  const found = [
    ...source.matchAll(
      /^ {2}((?:hooks|join|extras|mendHooks|wired|tistySkillsHooks)\w*):\s*"((?:[^"\\]|\\.)*)"/gm,
    ),
  ];
  return found.map(([, key, said]) => ({ key, said }));
};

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
    expect(t("wiredNeverRan")).toBe("Never ran");
    expect(fill("wiredRan", "10:00")).toBe("Last used: 10:00");
    adopt("es");
    expect(t("wiredNeverRan")).toBe("Nunca corrió");
    expect(fill("wiredRan", "10:00")).toBe("Último uso: 10:00");
    expect(t("wiredComplete")).toBe("Completar");
  });

  it("says the hooks paused in Door in both languages, for the row and for the card", () => {
    expect(t("wiredPaused")).toBe("Hooks paused in Door");
    expect(t("tistySkillsHooksMuted")).toBe("Paused in Door");
    adopt("es");
    expect(t("wiredPaused")).toBe("Hooks en pausa en Puerta");
    expect(t("tistySkillsHooksMuted")).toBe("En pausa en Puerta");
  });

  it("names the connected state Connected to Tisty", () => {
    expect(t("wiringOn")).toBe("Connected to Tisty");
    adopt("es");
    expect(t("wiringOn")).toBe("Conectado con Tisty");
  });
});
