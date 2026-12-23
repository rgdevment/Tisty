import { describe, expect, it } from "vitest";
import { syllabled } from "../ui/SpreadCard";

const shown = (title: string): string => syllabled(title).replace(/\u00ad/g, "-");

describe("the break points of a long word in a day of the week", () => {
  it("cuts between syllables, three letters or more on each side", () => {
    expect(shown("Revisar electrodomésticos")).toBe("Revisar elec-tro-do-més-ti-cos");
    expect(shown("Responsabilidades")).toBe("Res-pon-sa-bi-li-da-des");
  });

  it("keeps the pairs that sound as one together", () => {
    expect(shown("desarrolladores")).toBe("desa-rro-lla-do-res");
    expect(shown("aprovechamiento")).toBe("apro-ve-cha-miento");
  });

  it("never cuts inside a pair written with an h", () => {
    expect(shown("relationships photographers")).toBe("rela-tionships pho-to-graphers");
  });

  it("cuts only words of eight letters or more", () => {
    expect(shown("Responder a Camila")).toBe("Res-pon-der a Camila");
    expect(shown("Llamar al taller 2026")).toBe("Llamar al taller 2026");
  });
});
