import { describe, expect, it, vi } from "vitest";
import type { Filed } from "../core";
import { fill } from "../locales";
import { DOC, docCard } from "../markdown";
import { card, filed, inTextOrder, named, paged, pagesOf, under } from "../paging";
import { pictureChoices, shotAt, shotsOf, went } from "../ui/paging";

vi.mock("../plugins/blocks", async (original) => ({
  ...(await original<typeof import("../plugins/blocks")>()),
  blockShot: (one: Element) => (one as HTMLElement).dataset.shot ?? null,
}));

const all: Filed[] = [
  {
    id: "01A",
    file: "a3f1-0001",
    title: "Bases de datos",
    folder: null,
    archived: false,
    away: false,
  },
  {
    id: "01B",
    file: "a3f1-0002",
    title: "El pod",
    folder: null,
    archived: false,
    away: false,
    pageOf: "01A",
  },
  {
    id: "01C",
    file: "a3f1-0003",
    title: "El túnel",
    folder: null,
    archived: false,
    away: false,
    pageOf: "01A",
  },
  { id: "01D", file: "a3f1-0004", title: "Otro", folder: null, archived: false, away: false },
];

describe("the pages of a document", () => {
  it("comes back in the order the papers arrive in, which is the order they sit in", () => {
    expect(paged(all, "a3f1-0001")).toEqual(["a3f1-0002", "a3f1-0003"]);
  });

  it("is empty for a page, because a page holds none", () => {
    expect(pagesOf(all, "a3f1-0002")).toEqual([]);
  });

  it("is empty for a document nobody knows", () => {
    expect(paged(all, "a3f1-0009")).toEqual([]);
    expect(paged(undefined, "a3f1-0001")).toEqual([]);
  });

  it("finds the document a page belongs to, and none for a document of its own", () => {
    expect(under(all, filed(all, "a3f1-0002"))?.title).toBe("Bases de datos");
    expect(under(all, filed(all, "a3f1-0004"))).toBeUndefined();
  });
});

describe("what a body names", () => {
  it("does not count a card shown inside a fence, whichever marker wrote it", () => {
    for (const fence of ["```", "~~~"]) {
      const body = `# Libro\n\n${fence}md\n![Uno](tisty:doc/a-0001)\n${fence}\n\n![Dos](tisty:doc/a-0002)\n`;

      expect([...named(body)]).toEqual(["a-0002"]);
    }
  });

  it("reads a fence written inside a quote or a list item as code all the same", () => {
    for (const body of [
      "# Libro\n\n> ```\n> ![Uno](tisty:doc/a-0001)\n> ```\n\n![Dos](tisty:doc/a-0002)\n",
      "# Libro\n\n- ```\n  ![Uno](tisty:doc/a-0001)\n  ```\n\n![Dos](tisty:doc/a-0002)\n",
    ]) {
      expect([...named(body)]).toEqual(["a-0002"]);
    }
  });

  it("holds a fence open until it closes at least as wide as it opened", () => {
    const body =
      "# Libro\n\n````md\n```\n![Uno](tisty:doc/a-0001)\n```\n````\n\n![Dos](tisty:doc/a-0002)\n";

    expect([...named(body)]).toEqual(["a-0002"]);
  });

  it("counts the cards, and leaves a page merely mentioned in a sentence alone", () => {
    const body = "uno ![A](tisty:doc/a3f1-0002)\n\ncomo conté en [B](tisty:doc/a3f1-0003), ya está";

    expect([...named(body)]).toEqual(["a3f1-0002"]);
  });

  it("does not mistake an ordinary link or an attachment for a document", () => {
    const body = "[fuera](https://ejemplo.org) ![f](<attachments/charla-a3f9.mp4>)";

    expect(named(body).size).toBe(0);
  });

  it("counts nothing written inside code, which the core does not count either", () => {
    expect(named("`![A](tisty:doc/a3f1-0002)`").size).toBe(0);
    expect(named("```\n![A](tisty:doc/a3f1-0002)\n```").size).toBe(0);
  });

  it("reads a title that carries brackets, which the core reads too", () => {
    expect([...named(docCard("a3f1-0002", "Capítulo 1 [borrador]"))]).toEqual(["a3f1-0002"]);
  });

  it("refuses a label holding a link, which is what the core refuses", () => {
    expect(named("[uno [dos](tisty:doc/a3f1-0002)](tisty:doc/a3f1-0003)").has("a3f1-0003")).toBe(
      false,
    );
  });

  it("reads a destination wrapped in angles the same as a bare one", () => {
    expect([...named("![A](<tisty:doc/a3f1-0002>)")]).toEqual(["a3f1-0002"]);
  });

  it("names what the block put in the text points at, so putting one in is found again", () => {
    expect(card("a3f1-0002", "El pod").attrs.src).toBe(`${DOC}a3f1-0002`);
    expect(named(`ya está: ${docCard("a3f1-0002", "El pod")}`).has("a3f1-0002")).toBe(true);
  });
});

describe("the order a book is read in", () => {
  const page = (file: string, title: string): Filed => ({
    id: file,
    file,
    title,
    folder: null,
    archived: false,
    away: false,
    pageOf: "01A",
  });

  const held = [page("a-0002", "Uno"), page("a-0003", "Dos"), page("a-0004", "Tres")];

  it("takes the pages the text names, where it names them", () => {
    const said = inTextOrder(held, ["a-0004", "a-0002", "a-0003"]);

    expect(said.map((one) => one.file)).toEqual(["a-0004", "a-0002", "a-0003"]);
  });

  it("leaves the ones it does not name exactly where they were", () => {
    const said = inTextOrder(held, ["a-0004"]);

    expect(said.map((one) => one.file)).toEqual(["a-0002", "a-0003", "a-0004"]);
  });

  it("deals the named ones back out between their own places, moving no other", () => {
    const said = inTextOrder(held, ["a-0004", "a-0002"]);

    expect(said.map((one) => one.file)).toEqual(["a-0004", "a-0003", "a-0002"]);
  });

  it("says nothing about a name the document does not hold", () => {
    const said = inTextOrder(held, ["a-9999", "a-0003"]);

    expect(said.map((one) => one.file)).toEqual(["a-0002", "a-0003", "a-0004"]);
  });

  it("keeps the log's order when the text names none of them", () => {
    expect(inTextOrder(held, []).map((one) => one.file)).toEqual(["a-0002", "a-0003", "a-0004"]);
  });
});

describe("a name a sentence says more than once", () => {
  it("is written in every place the sentence says it", () => {
    const said = fill("pageOfSure", "Notas", "Diario");

    expect(said).not.toContain("{other}");
    expect(said).not.toContain("{name}");
    expect(said.split("Diario").length - 1).toBeGreaterThan(1);
  });
});

describe("the pictures of a page that a plugin's block takes part in", () => {
  const SHOT = "data:image/svg+xml;charset=utf-8,%3Csvg%2F%3E";
  const block = (at: string, more = "shows drawn", shot = SHOT) =>
    `<figure class="plugin-block ${more}" data-at="${at}" data-language="chart" data-shot="${shot}"><iframe></iframe></figure>`;
  const body = (html: string) => {
    document.body.innerHTML = `<article class="page">${html}</article>`;
    return document;
  };

  it("is one to look at once it has told what it shows, among the images and diagrams in order", () => {
    const at = body(
      `<p data-at="0-5"><img src="asset://a.jpg" alt="a"></p>${block("6-30")}<figure class="diagram drawn" data-at="31-40"><svg xmlns="http://www.w3.org/2000/svg"><text>d</text></svg></figure>${block("41-50")}`,
    );

    const shots = shotsOf(at);

    expect(shots).toHaveLength(4);
    expect(shots[1]).toEqual({ src: SHOT, kept: null, alt: "" });
    expect(shots[3]).toEqual({ src: SHOT, kept: null, alt: "" });
    expect(shots[0].alt).toBe("a");
  });

  it("is looked at with a click on it, by the place it takes among the pictures", () => {
    const at = body(`<p data-at="0-5"><img src="asset://a.jpg"></p>${block("6-30")}`);
    const figure = at.querySelector("figure") as Element;

    expect(went(figure, false)).toEqual({ kind: "picture", nth: 1 });
    expect(shotAt(at, figure)).toBe(1);
    expect(shotAt(at, at.querySelector("iframe"))).toBe(1);
    expect(shotAt(at, null)).toBeNull();
  });

  it("is left alone by a click while it shows nothing drawn, and is no picture of the page", () => {
    const at = body(`${block("0-30", "shows")}${block("31-60", "")}`);

    for (const figure of at.querySelectorAll("figure")) {
      expect(went(figure, false)).toBeNull();
      expect(shotAt(at, figure)).toBeNull();
    }
    expect(shotsOf(at)).toEqual([]);
  });

  it("is left alone by a click that selects, as the rest of the page's pictures are", () => {
    const at = body(block("0-30"));

    expect(went(at.querySelector("figure") as Element, true)).toBeNull();
  });

  it("is no picture inside a folded detail or a card, and is one inside an open one", () => {
    const at = body(
      `<details>${block("0-30")}</details><details open>${block("31-60")}</details><div class="doc-card">${block("61-90")}</div>`,
    );

    expect(shotsOf(at)).toHaveLength(1);
    expect(shotAt(at, at.querySelectorAll("figure")[1])).toBe(0);
    expect(shotAt(at, at.querySelectorAll("figure")[0])).toBeNull();
  });

  it("leaves a widget alone as before", () => {
    const at = body(
      '<figure class="widget drawn" data-at="0-30"><img src="asset://w.png"></figure>',
    );

    expect(shotsOf(at)).toEqual([]);
    expect(went(at.querySelector("img") as Element, false)).toBeNull();
  });

  it("is offered the way to look at it large, and none to save or open since Tisty keeps no file of it", () => {
    const at = body(block("0-30"));
    const choices = pictureChoices(shotsOf(at), 0, {
      look: () => {},
      save: () => {},
      open: () => {},
    });

    expect(choices.map((one) => one.key)).toEqual(["look"]);
  });
});
