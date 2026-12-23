import { describe, expect, it } from "vitest";
import { syllabled } from "../ui/SpreadCard";

const shown = (title: string): string => syllabled(title).replace(/\u00ad/g, "-");

describe("the break points of a long word in a day of the week", () => {
  it("cuts between syllables, four letters or more on each side", () => {
    expect(shown("Revisar electrodomésticos")).toBe("Revisar elec-tro-do-més-ticos");
    expect(shown("Responsabilidades")).toBe("Respon-sa-bi-li-dades");
  });

  it("keeps the pairs that sound as one together", () => {
    expect(shown("desarrolladores")).toBe("desa-rro-lla-dores");
    expect(shown("aprovechamiento")).toBe("apro-ve-cha-miento");
  });

  it("never cuts inside a pair written with an h", () => {
    expect(shown("relationships photographers")).toBe("rela-tionships photo-graphers");
  });

  it("cuts only words of twelve letters or more", () => {
    expect(shown("Preparar la presentación")).toBe("Preparar la presen-ta-ción");
    expect(shown("Llamar al taller 2026")).toBe("Llamar al taller 2026");
  });
});
