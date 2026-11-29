import { describe, expect, it } from "vitest";
import { joined, nameOf, piecesOf, titleOf } from "../ui/heldFiles";

describe("the pieces a landing file is written as", () => {
  it("splits on blank lines, trims and drops empties", () => {
    expect(piecesOf("  ![a](a.png)\n\n\n\n[b.pdf](b.pdf)  \n\n   ")).toEqual([
      "![a](a.png)",
      "[b.pdf](b.pdf)",
    ]);
    expect(piecesOf("")).toEqual([]);
  });

  it("appends in order and skips what is already held", () => {
    expect(joined(["[a](a)"], "[b](b)\n\n[a](a)\n\n[c](c)")).toEqual([
      "[a](a)",
      "[b](b)",
      "[c](c)",
    ]);
  });

  it("skips a repeat within the same batch", () => {
    expect(joined([], "[a](a)\n\n[a](a)\n\n[b](b)")).toEqual(["[a](a)", "[b](b)"]);
  });

  it("names a piece by its link text, or by itself when it is not a link", () => {
    expect(nameOf("![shot.png](x/shot.png)")).toBe("shot.png");
    expect(nameOf("[doc.pdf](doc.pdf)")).toBe("doc.pdf");
    expect(nameOf("plain words")).toBe("plain words");
    expect(nameOf("[](x)")).toBe("[](x)");
  });

  it("titles a file without its extension", () => {
    expect(titleOf("![Captura 2026-11-29 a las 10.00.png](c.png)")).toBe(
      "Captura 2026-11-29 a las 10.00",
    );
    expect(titleOf("[notes.tar.gz](n)")).toBe("notes.tar");
  });

  it("keeps a dotfile and a name without a dot whole", () => {
    expect(titleOf("[.env](e)")).toBe(".env");
    expect(titleOf("[README](r)")).toBe("README");
  });
});
