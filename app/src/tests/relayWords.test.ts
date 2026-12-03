import en from "@locales/en/app/relay.json";
import es from "@locales/es/app/relay.json";
import { beforeEach, describe, expect, it } from "vitest";
import { adopt, fill, t } from "../locales";

const relayEn: Record<string, string> = en;
const relayEs: Record<string, string> = es;

const placeholders = (said: string) => (said.match(/\{\w+\}/g) ?? []).sort();

beforeEach(() => adopt("en"));

describe("the words of the continue card", () => {
  it("has the same keys in English and in Spanish, none empty", () => {
    expect(Object.keys(relayEs)).toEqual(Object.keys(relayEn));
    for (const side of [relayEn, relayEs]) {
      for (const [key, said] of Object.entries(side)) {
        expect(said.trim().length, key).toBeGreaterThan(0);
      }
    }
  });

  it("keeps the same placeholders in both languages", () => {
    for (const key of Object.keys(relayEn) as (keyof typeof relayEn)[]) {
      expect(placeholders(relayEs[key]), key).toEqual(placeholders(relayEn[key]));
    }
  });

  it("differs between the two languages for every sentence", () => {
    const same = Object.keys(relayEn).filter(
      (key) => relayEn[key as keyof typeof relayEn] === relayEs[key as keyof typeof relayEs],
    );
    expect(same).toEqual([]);
  });

  it("reaches the app's dictionary in both languages", () => {
    expect(t("pickup")).toBe("Pick up");
    expect(t("relayHand")).toBe("Get it ready for another computer");
    expect(fill("relayOn", "Studio")).toBe("on Studio");
    adopt("es");
    expect(t("pickup")).toBe("Retomar");
    expect(t("relayHand")).toBe("Dejar listo para otro equipo");
    expect(fill("relayOn", "Studio")).toBe("en Studio");
  });
});
