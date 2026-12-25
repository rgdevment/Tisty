import { describe, expect, it } from "vitest";
import { laidOver, movedMeanwhile } from "../ui/tableMeanwhile";

const fence = (body: string) => `\`\`\`chart\n${body}\n\`\`\`\n`;
const table = (name: string, more = "") => `| ${name} | n |\n| --- | --- |\n| uno | 1 |\n${more}`;
const page = (...blocks: string[]) => `# T\n\n${blocks.map((one) => `${one}\n`).join("")}Fin\n`;

const A = fence("id:A\n\nuno");
const B = fence("id:B\n\nuno");
const ROW = "| dos | 2 |\n";

describe("words that come late to a block that was moved", () => {
  it.each([
    ["written at its end, moved up", page(A, B), [A, fence("id:B\n\nuno\nmío")], [B, A]],
    ["written at its end, moved down", page(B, A), [fence("id:B\n\nuno\nmío"), A], [A, B]],
    ["written at its start, moved down", page(B, A), [fence("mío\nid:B\n\nuno"), A], [A, B]],
    ["written at its start, moved up", page(A, B), [A, fence("mío\nid:B\n\nuno")], [B, A]],
  ])("go with a fence %s", (_, was, next, now) => {
    const own = next.find((one) => one.includes("mío")) ?? "";
    const wanted = now.map((one) => (one === B ? own : one));
    expect(laidOver(was, page(...next), page(...now))).toBe(page(...wanted));
  });

  it.each([
    [0, "down"],
    [1, "up"],
  ])("go with table %i moved %s", (nth) => {
    const both = [table("A"), table("B")];
    const next = both.map((one, at) => (at === nth ? one + ROW : one));
    const was = page(...both);
    const asked = page(...next);
    expect(laidOver(was, asked, page(...both.reverse()))).toBe(page(...next.reverse()));
  });

  it("go with their table below an item that holds a fence", () => {
    const item = "- ```js\n  a\n  ```\n";
    const own = table("B", ROW);
    expect(
      laidOver(
        page(item, table("A"), table("B")),
        page(item, table("A"), own),
        page(item, table("B"), table("A")),
      ),
    ).toBe(page(item, own, table("A")));
  });

  it("find no place when the block was moved and changed too", () => {
    const next = page(A, fence("id:B\n\nuno\nmío"));
    const both = page(fence("id:B\n\ndos\nuno"), fence("id:A\n\ntres\nuno"));
    expect(laidOver(page(A, B), next, both)).toBeNull();
    expect(laidOver(page(A, B), next, page(fence("id:B\n\ndos\nuno"), A))).toBeNull();
  });
});

it("words that come late to a block taken out never go to the one put in its place", () => {
  const next = page(fence("id:B\n\nuno\nmío"), A);
  expect(laidOver(page(B, A), next, page(A, A))).toBeNull();
});

describe("words that come late to a block that was not moved", () => {
  it("stay in it when one that begins alike is put above", () => {
    const next = page(fence("mío\nid:B\n\nuno"));
    expect(laidOver(page(B), next, page(A, B))).toBe(page(A, fence("mío\nid:B\n\nuno")));
  });

  it("land in it though another line ends as it does", () => {
    const was = "Comprar pan\n\npan y leche\n\nFin\n";
    const next = "Comprar pan\n\nel pan y leche\n\nFin\n";
    expect(laidOver(was, next, "Comprar pan\n\npan\n\nFin\n")).toBe(
      "Comprar pan\n\nel pan\n\nFin\n",
    );
  });

  it("land in it when words above changed, and when both did", () => {
    const was = `Hola\n\n${table("A", ROW)}`;
    const next = `Hola\n\n${table("A", ROW.replace("2", "3"))}`;
    const now = `Hola a todos\n\n${table("A", ROW)}`;
    expect(laidOver(was, next, now)).toBe(`Hola a todos\n\n${table("A", ROW.replace("2", "3"))}`);
    expect(laidOver(was, next, now.replace("uno", "una"))).toBe(
      `Hola a todos\n\n${table("A", ROW.replace("2", "3")).replace("uno", "una")}`,
    );
  });
});

describe("words that come late beside a line that only holds the same letters", () => {
  it.each([
    ["Compras", "## Compras"],
    ["pan", "- [ ] pan"],
    ["Fin", "Por Fin"],
  ])("never cut %s, which now says %s", (said, now) => {
    const laid = laidOver(`Hola\n\n${said}\n`, `Hola\n\nmio\n\n${said}\n`, `Hola\n\n${now}\n`);
    expect(laid).toBe(`Hola\n\nmio\n\n${now}\n`);
  });

  it.each([
    ["pan\n\nLista\n", "pan y uvas\n\nLista\n", "Lista\n\n## Tostadas con pan\n"],
    ["pan\n\nFin\n", "el pan\n\nFin\n", "Fin\n\nmazapan\n"],
    ["Fin\n\npan", "Fin\n\nel pan", "pan rallado\n\nFin"],
  ])("find no place once their own block is gone: %j", (was, next, now) => {
    expect(laidOver(was, next, now)).toBeNull();
  });

  it("stay in their own when a new block holds the same lines among others", () => {
    const now = "pan\nuvas y té\n\n```\npan\nuvas\nté\n```\n";
    expect(laidOver("pan\nuvas\n", "mi pan\nuvas\n", now)).toBe(`mi ${now}`);
  });

  it("find no place in the block it changed places with", () => {
    const was = "Comprar pan\n\npan\n";
    expect(laidOver(was, "Comprar pan\n\nmi pan\n", "pan\n\nComprar pan\n")).toBeNull();
  });
});

describe("a table whose document changed meanwhile", () => {
  const was = page("Hola", table("A"), table("B"));
  const at = [was.indexOf("| B"), was.indexOf("\nFin")] as const;

  it("keeps its turn when words above and below it changed", () => {
    expect(movedMeanwhile(was, `Hey${was.slice(0, -4)}Al fin\n`, at)).toBe(false);
  });

  it("loses it when it was moved past another", () => {
    expect(movedMeanwhile(was, page("Hola", table("B"), table("A")), at)).toBe(true);
  });
});
