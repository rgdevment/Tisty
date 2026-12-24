import { renderHook } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import {
  asideForgotten,
  asideTaken,
  asideWords,
  letAsideGo,
  setAside,
  setAsideToo,
  useAside,
} from "../keptAside";
import { cut, kept, leftUnsaved, unansweredWords } from "../saving";

describe("words a save refused for good", () => {
  it("are kept aside while the document stays, never sent again, and closing does not ask", async () => {
    for (const code of ["documentTooLong", "documentLocked"]) {
      let sent = 0;
      await kept("aparte", `leche ${code}`, () => {
        sent += 1;
        return Promise.reject({ code });
      }).catch(() => {});

      expect(asideWords("aparte"), code).toBe(`leche ${code}`);
      expect(unansweredWords("aparte"), code).toBeUndefined();
      expect(await leftUnsaved(), code).toBe(false);
      expect(sent, code).toBe(1);
    }
    letAsideGo("aparte");
  });

  it("are kept aside for a document that went to the trash, never sent again", async () => {
    let sent = 0;
    await kept("papelera", "leche", () => {
      sent += 1;
      return Promise.reject({ code: "inTrash" });
    }).catch(() => {});

    expect(asideWords("papelera")).toBe("leche");
    expect(unansweredWords("papelera")).toBeUndefined();
    expect(await leftUnsaved()).toBe(false);
    expect(sent).toBe(1);
    letAsideGo("papelera");
  });

  it("are not kept for a document that is gone", async () => {
    await kept("borrado", "leche", () => Promise.reject({ code: "noSuchDoc" })).catch(() => {});

    expect(asideWords("borrado")).toBeUndefined();
    cut("borrado");
  });

  it("stay on this computer after Tisty closes and opens again, until they are let go", async () => {
    setAside("guardado", "huevos");
    vi.resetModules();
    const again = await import("../keptAside");

    expect(again.asideWords("guardado")).toBe("huevos");
    again.letAsideGo("guardado");
    expect(again.asideWords("guardado")).toBeUndefined();
    letAsideGo("guardado");
  });

  const shownFor = (id: string) => renderHook(() => useAside(id)).result.current?.words;

  it("are offered one after another, and none takes the place of another", () => {
    setAside("dos", "leche");
    for (const words of ["huevos", "pan", "huevos"]) setAsideToo("dos", words);

    for (const words of ["leche", "huevos", "pan"]) {
      expect(shownFor("dos")).toBe(words);
      asideTaken("dos", words);
    }
    expect(shownFor("dos")).toBeUndefined();
  });

  it("are let go by what they say, whatever a save kept or let go while the person was asked", () => {
    setAsideToo("tres", "lo del bloque");
    setAside("tres", "la página");
    asideTaken("tres", "lo del bloque");
    expect(shownFor("tres")).toBe("la página");

    setAsideToo("tres", "lo del bloque");
    letAsideGo("tres");
    asideTaken("tres", "la página");
    expect(shownFor("tres")).toBe("lo del bloque");
    asideForgotten("tres");
  });

  it("outlive a save that is refused later and the one that lands after it", () => {
    setAsideToo("bloque", "lo del bloque");
    setAside("bloque", "la página");
    letAsideGo("bloque");
    letAsideGo("bloque");

    expect(shownFor("bloque")).toBe("lo del bloque");
    asideForgotten("bloque");
    expect(shownFor("bloque")).toBeUndefined();
  });
});
