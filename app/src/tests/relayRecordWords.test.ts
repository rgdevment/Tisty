import en from "@locales/en/app/relayRecord.json";
import es from "@locales/es/app/relayRecord.json";
import { beforeEach, describe, expect, it } from "vitest";
import { adopt, fill, t } from "../locales";

const relayRecordEn: Record<string, string> = en;
const relayRecordEs: Record<string, string> = es;

const holes = (said: string) => [...said.matchAll(/\{(\w+)\}/g)].map((one) => one[1]).sort();

describe("the words of the relay record", () => {
  it("has the same keys in English and in Spanish, none empty", () => {
    expect(Object.keys(relayRecordEs)).toEqual(Object.keys(relayRecordEn));
    for (const side of [relayRecordEn, relayRecordEs]) {
      for (const [key, said] of Object.entries(side)) {
        expect(said.trim().length, key).toBeGreaterThan(0);
      }
    }
  });

  it("fills the same holes in both languages", () => {
    for (const key of Object.keys(relayRecordEn) as (keyof typeof relayRecordEn)[]) {
      expect(holes(relayRecordEs[key]), key).toEqual(holes(relayRecordEn[key]));
    }
  });

  it("never mentions a path, an address or a tool by name", () => {
    for (const side of [relayRecordEn, relayRecordEs]) {
      for (const [key, said] of Object.entries(side)) {
        expect(said, key).not.toMatch(/https?:\/\/|[A-Za-z]:\\|Claude|Codex|Cursor/);
      }
    }
  });
});

describe("the relay words reach the app's dictionary", () => {
  beforeEach(() => adopt("en"));

  it("answers in the language adopted", () => {
    expect(t("relayRecordTitle")).toBe(relayRecordEn.relayRecordTitle);
    adopt("es");
    expect(t("relayRecordTitle")).toBe(relayRecordEs.relayRecordTitle);
  });

  it("fills the number of pending projects", () => {
    expect(fill("relayRecordPendingMany", "3")).toBe("3 new projects not sent");
    adopt("es");
    expect(fill("relayRecordPendingMany", "3")).toBe("3 proyectos nuevos sin enviar");
  });

  it("fills the figures of a row", () => {
    expect(fill("relayRecordFigures", "2", "1")).toBe("2 uncommitted · 1 not pushed");
  });
});
