import { describe, expect, it } from "vitest";
import { type Dictionary, dictionaryOf, sayIn } from "../src/words";

describe("the studio's words", () => {
  it("say each word in its language, and in English for one that has no words", () => {
    const said = (locale: string) => sayIn(dictionaryOf(locale))("diagramFlow");

    expect(said("en")).toBe("Freeform diagram");
    expect(said("es")).not.toBe(said("en"));
    expect(said("fr")).not.toBe(said("en"));
    expect(said("xx")).toBe(said("en"));
    expect(said("xx-YY")).toBe(said("en"));
    expect(said("")).toBe(said("en"));
    expect(said("es-CL")).toBe(said("es"));
    expect(said("fr_CA")).toBe(said("fr"));
    expect(said("EN-us")).toBe(said("en"));
  });

  it("fill the name a word carries, as many times as it says it", () => {
    const saying = sayIn({ colorGray: "{{name}} and {{name}}" } as Dictionary);

    expect(saying("colorGray", "$&")).toBe("$& and $&");
    expect(saying("colorGray")).toBe(" and ");
  });
});
