import { describe, expect, it } from "vitest";
import { applied, type Span } from "../ui/pageEdits";
import { penned } from "../ui/pagePens";

const BS = "\\";
const TEXT = "Si tienes, ==descífrala antes de actualizar=={pink} con la versión.";
const PHRASE = "descífrala antes de actualizar";
const OPEN = TEXT.indexOf("==");
const WORDS = TEXT.indexOf(PHRASE);
const BODY = WORDS + PHRASE.length;
const END = BODY + "=={pink}".length;

const CLOSES = [
  ["yellow", "=="],
  ["green", "=={green}"],
  ["pink", "=={pink}"],
  ["nothing", ""],
] as const;

const pressed = (text: string, one: Span, close: string) => {
  const done = penned(text, one, close);
  return done && { text: applied(text, done.change), words: done.words };
};

const wordsOf = (text: string, one: Span, close: string) => {
  const done = pressed(text, one, close);
  return done?.text.slice(done.words.from, done.words.to);
};

describe("a colour pressed over a highlight written with a colour", () => {
  const selections: [string, Span][] = [
    ["the exact words", { from: WORDS, to: BODY }],
    ["the words with their walls", { from: OPEN, to: END }],
    ["a part inside", { from: WORDS + 4, to: WORDS + 12 }],
  ];

  describe.each(selections)("over %s", (_, one) => {
    it.each([
      ["yellow", "==", "Si tienes, ==descífrala antes de actualizar== con la versión."],
      [
        "green",
        "=={green}",
        "Si tienes, ==descífrala antes de actualizar=={green} con la versión.",
      ],
      ["pink", "=={pink}", "Si tienes, descífrala antes de actualizar con la versión."],
      ["nothing", "", "Si tienes, descífrala antes de actualizar con la versión."],
    ])("with %s", (_name, close, expected) => {
      expect(pressed(TEXT, one, close)?.text).toBe(expected);
    });
  });

  it("keeps the exact words chosen after each press", () => {
    for (const [, close] of CLOSES)
      expect(wordsOf(TEXT, { from: WORDS, to: BODY }, close)).toBe(PHRASE);
  });

  it("covers the words inside a part chosen after each press", () => {
    const inner = { from: WORDS + 4, to: WORDS + 12 };
    for (const [, close] of CLOSES)
      expect(wordsOf(TEXT, inner, close)).toBe(TEXT.slice(inner.from, inner.to));
  });

  it("holds the words inside the span chosen when the walls were chosen too", () => {
    for (const [, close] of CLOSES)
      expect(wordsOf(TEXT, { from: OPEN, to: END }, close)).toContain(PHRASE);
  });

  it("never leaves a colour tail loose or doubles the walls", () => {
    for (const one of selections.map(([, span]) => span))
      for (const [, close] of CLOSES) {
        const text = pressed(TEXT, one, close)?.text ?? "";
        expect(text).not.toContain("====");
        expect(text).not.toMatch(/\}\{|\{pink\}\{pink\}/);
        expect(text).not.toMatch(/(?<!=)\{pink\}/);
      }
  });
});

describe("a colour pressed over a selection that crosses the edge of a highlight", () => {
  it.each([
    [
      "yellow",
      "==",
      "Si ==tienes, descífrala antes de actualizar== con la versión.",
      "Si tienes, ==descífrala antes de actualizar con la versi==ón.",
    ],
    [
      "green",
      "=={green}",
      "Si ==tienes, descífrala antes de actualizar=={green} con la versión.",
      "Si tienes, ==descífrala antes de actualizar con la versi=={green}ón.",
    ],
    [
      "pink",
      "=={pink}",
      "Si ==tienes, descífrala antes de actualizar=={pink} con la versión.",
      "Si tienes, ==descífrala antes de actualizar con la versi=={pink}ón.",
    ],
    [
      "nothing",
      "",
      "Si tienes, descífrala antes de actualizar con la versión.",
      "Si tienes, descífrala antes de actualizar con la versión.",
    ],
  ])("joins it all in one highlight with %s", (_, close, left, right) => {
    const before = { from: 3, to: WORDS + 6 };
    const after = { from: BODY - 5, to: TEXT.length - 3 };
    expect(pressed(TEXT, before, close)?.text).toBe(left);
    expect(pressed(TEXT, after, close)?.text).toBe(right);
  });

  it("keeps the chosen words chosen", () => {
    const before = { from: 3, to: WORDS + 6 };
    const after = { from: BODY - 5, to: TEXT.length - 3 };
    for (const [, close] of CLOSES) {
      expect(wordsOf(TEXT, before, close)).toBe("tienes, descíf");
      expect(wordsOf(TEXT, after, close)).toBe("lizar con la versi");
    }
  });
});

describe("a colour pressed with the cursor", () => {
  const inside = { from: WORDS + 5, to: WORDS + 5 };

  it.each([
    ["yellow", "==", "Si tienes, ==descífrala antes de actualizar== con la versión."],
    ["green", "=={green}", "Si tienes, ==descífrala antes de actualizar=={green} con la versión."],
    ["pink", "=={pink}", "Si tienes, descífrala antes de actualizar con la versión."],
    ["nothing", "", "Si tienes, descífrala antes de actualizar con la versión."],
  ])("inside the highlight acts on it with %s", (_, close, expected) => {
    expect(pressed(TEXT, inside, close)?.text).toBe(expected);
  });

  it.each(CLOSES)("right after the close does nothing with %s", (_, close) => {
    expect(penned(TEXT, { from: END, to: END }, close)).toBeNull();
  });

  it.each(CLOSES)("between the opening marks does nothing with %s", (_, close) => {
    expect(penned(TEXT, { from: OPEN + 1, to: OPEN + 1 }, close)).toBeNull();
  });

  it("acts from just after the opening to the end of the words", () => {
    expect(pressed(TEXT, { from: OPEN + 2, to: OPEN + 2 }, "")?.text).toBe(
      "Si tienes, descífrala antes de actualizar con la versión.",
    );
    expect(pressed(TEXT, { from: BODY, to: BODY }, "")?.text).toBe(
      "Si tienes, descífrala antes de actualizar con la versión.",
    );
  });

  it.each(CLOSES)("on text without a highlight does nothing with %s", (_, close) => {
    expect(penned(TEXT, { from: 3, to: 3 }, close)).toBeNull();
  });
});

describe("a colour pressed over text without a highlight", () => {
  const plain = { from: 0, to: 2 };

  it.each([
    ["yellow", "==", "==Si== tienes, ==descífrala antes de actualizar=={pink} con la versión."],
    [
      "green",
      "=={green}",
      "==Si=={green} tienes, ==descífrala antes de actualizar=={pink} con la versión.",
    ],
    [
      "pink",
      "=={pink}",
      "==Si=={pink} tienes, ==descífrala antes de actualizar=={pink} con la versión.",
    ],
  ])("puts a highlight on it with %s", (_, close, expected) => {
    expect(pressed(TEXT, plain, close)?.text).toBe(expected);
    expect(wordsOf(TEXT, plain, close)).toBe("Si");
  });

  it("does nothing to take a highlight off", () => {
    expect(penned(TEXT, plain, "")).toBeNull();
  });
});

describe("a colour pressed over several lines", () => {
  it("highlights each line of a callout and keeps its quote marks", () => {
    const text = "> [!NOTE]\n> uno dos\n> tres ==cuatro=={pink}\n";
    const one = { from: text.indexOf("uno"), to: text.indexOf("cuatro") + 6 };
    expect(pressed(text, one, "==")?.text).toBe("> [!NOTE]\n> ==uno dos==\n> ==tres cuatro==\n");
    expect(pressed(text, one, "=={green}")?.text).toBe(
      "> [!NOTE]\n> ==uno dos=={green}\n> ==tres cuatro=={green}\n",
    );
    expect(pressed(text, one, "")?.text).toBe("> [!NOTE]\n> uno dos\n> tres cuatro\n");
  });

  it("keeps Windows line ends", () => {
    const text = "uno dos\r\ntres ==cuatro=={pink}\r\n";
    const one = { from: 0, to: text.length - 2 };
    expect(pressed(text, one, "==")?.text).toBe("==uno dos==\r\n==tres cuatro==\r\n");
    expect(pressed(text, one, "")?.text).toBe("uno dos\r\ntres cuatro\r\n");
  });

  it("leaves a table out of a selection that holds it", () => {
    const text = "Antes\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\nDespués\n";
    const one = { from: 0, to: text.length - 1 };
    expect(pressed(text, one, "==")?.text).toBe(
      "==Antes==\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n==Después==\n",
    );
    expect(penned(text, one, "")).toBeNull();
  });
});

describe("code and colours out of the palette", () => {
  it("never reads a highlight inside inline code", () => {
    const text = "usa `==x==` aquí\n";
    expect(penned(text, { from: 8, to: 8 }, "")).toBeNull();
    expect(penned(text, { from: 0, to: text.length - 1 }, "")).toBeNull();
    expect(pressed(text, { from: 0, to: text.length - 1 }, "==")?.text).toBe(
      "==usa `==x==` aquí==\n",
    );
  });

  it("takes a colour out of the palette for text and not for a wall", () => {
    const text = "a ==b=={chartreuse} c\n";
    expect(pressed(text, { from: 5, to: 5 }, "")?.text).toBe("a b{chartreuse} c\n");
    expect(pressed(text, { from: 0, to: text.length - 1 }, "=={green}")?.text).toBe(
      "==a b{chartreuse} c=={green}\n",
    );
  });

  it("reads no highlight out of runs of three equal signs", () => {
    const text = "a === b === c\n";
    expect(penned(text, { from: 0, to: text.length - 1 }, "")).toBeNull();
  });
});

describe("a highlight over a line that ends in a hard break", () => {
  const text = `> **TL;DR**${BS}\n> texto\n`;
  const one = { from: 2, to: text.indexOf(BS) + 1 };

  it.each([
    ["yellow", "==", `> ==**TL;DR**==${BS}\n> texto\n`],
    ["green", "=={green}", `> ==**TL;DR**=={green}${BS}\n> texto\n`],
    ["pink", "=={pink}", `> ==**TL;DR**=={pink}${BS}\n> texto\n`],
  ])("keeps the backslash outside with %s", (_, close, expected) => {
    expect(pressed(text, one, close)?.text).toBe(expected);
  });
});

describe("a highlight broken into equal signs and a colour tail", () => {
  const broken = "Si tienes, ====descífrala antes de actualizar{pink} con la versión.";
  const at = broken.indexOf(PHRASE);
  const tail = broken.indexOf("{pink}");
  const only = { from: at, to: tail };
  const whole = { from: broken.indexOf("===="), to: tail + "{pink}".length };
  const stuck = { from: broken.indexOf("===="), to: tail };
  const tailed = { from: at, to: tail + "{pink}".length };

  it.each([
    ["nothing", "", "Si tienes, descífrala antes de actualizar con la versión."],
    ["yellow", "==", "Si tienes, ==descífrala antes de actualizar== con la versión."],
    ["green", "=={green}", "Si tienes, ==descífrala antes de actualizar=={green} con la versión."],
    ["pink", "=={pink}", "Si tienes, ==descífrala antes de actualizar=={pink} con la versión."],
  ])("is mended with %s over the words alone", (_, close, expected) => {
    expect(pressed(broken, only, close)?.text).toBe(expected);
    expect(wordsOf(broken, only, close)).toBe(PHRASE);
  });

  it.each([
    ["nothing", ""],
    ["yellow", "=="],
    ["green", "=={green}"],
  ])("is mended with %s when the equal signs and the tail are chosen too", (_, close) => {
    const expected = pressed(broken, only, close)?.text;
    for (const one of [whole, stuck, tailed]) {
      expect(pressed(broken, one, close)?.text).toBe(expected);
      expect(wordsOf(broken, one, close)).toBe(PHRASE);
    }
  });

  it.each(["x == y", "a ==b c", "a=={pink}", "a =b{pink} c", "a ====hola{chartreuse} b"])(
    "takes nothing off a lone %j",
    (text) => {
      expect(penned(text, { from: 0, to: text.length }, "")).toBeNull();
    },
  );

  it("does not mend a run of equal signs without a colour tail", () => {
    const text = "a ====hola b";
    const one = { from: text.indexOf("hola"), to: text.indexOf("hola") + 4 };
    expect(penned(text, one, "")).toBeNull();
    expect(pressed(text, one, "==")?.text).toBe("a ======hola== b");
  });

  it("does not mend a colour out of the palette", () => {
    const text = "a ====hola{chartreuse} b";
    const one = { from: text.indexOf("hola"), to: text.indexOf("hola") + 4 };
    expect(penned(text, one, "")).toBeNull();
  });

  it("does not mend with only one equal sign in front", () => {
    const text = "a =hola{pink} b";
    const one = { from: text.indexOf("hola"), to: text.indexOf("hola") + 4 };
    expect(penned(text, one, "")).toBeNull();
    expect(pressed(text, one, "==")?.text).toBe("a =" + "==hola==" + "{pink} b");
  });

  it("does not mend with the cursor alone", () => {
    for (const [, close] of CLOSES)
      expect(penned(broken, { from: at + 3, to: at + 3 }, close)).toBeNull();
  });
});

describe("a broken highlight mended from a selection that starts or ends anywhere in it", () => {
  const text = "Un caso dañado: ====revisa la copia vieja{pink} quedó así.";
  const start = text.indexOf("revisa") + 1;
  const brace = text.indexOf("{pink}");

  it.each([
    ["nothing", "", "Un caso dañado: revisa la copia vieja quedó así."],
    ["pink", "=={pink}", "Un caso dañado: ==revisa la copia vieja=={pink} quedó así."],
    ["green", "=={green}", "Un caso dañado: ==revisa la copia vieja=={green} quedó así."],
  ])("from inside the first word to just past the brace with %s", (_, close, expected) => {
    const one = { from: start, to: brace + 2 };
    expect(pressed(text, one, close)?.text).toBe(expected);
    expect(wordsOf(text, one, close)).toBe("revisa la copia vieja");
  });

  it.each([
    ["nothing", "", "Un caso dañado: revisa la copia vieja quedó así."],
    ["yellow", "==", "Un caso dañado: ==revisa la copia vieja== quedó así."],
    ["green", "=={green}", "Un caso dañado: ==revisa la copia vieja=={green} quedó así."],
  ])("over the whole line with %s", (_, close, expected) => {
    expect(pressed(text, { from: 0, to: text.length }, close)?.text).toBe(expected);
  });

  it("does not mend a tail that follows a space", () => {
    const lone = "x ==y {red} z";
    expect(penned(lone, { from: 0, to: lone.length }, "")).toBeNull();
  });

  it("takes a valid highlight off as it is when the line has one", () => {
    const valid = "u ==v=={pink} w";
    expect(pressed(valid, { from: 0, to: valid.length }, "")?.text).toBe("u v w");
  });
});

describe("a colour over lines that are fences or callout headers", () => {
  it("leaves the marker of a callout alone", () => {
    const text = "uno dos\n\n> [!TIP]\n> tres cuatro\n\ncinco seis";
    const one = { from: 4, to: text.length - 3 };
    expect(pressed(text, one, "=={green}")?.text).toBe(
      "uno ==dos=={green}\n\n> [!TIP]\n> ==tres cuatro=={green}\n\n==cinco s=={green}eis",
    );
  });

  it("leaves the lines of a colon fence alone", () => {
    const text = "uno dos\n\n:::details Título\n\ntres\n\n:::\n\ncinco seis";
    const one = { from: 4, to: text.length - 3 };
    const done = pressed(text, one, "=={green}")?.text ?? "";
    expect(done).toContain("\n:::details Título\n");
    expect(done).toContain("\n:::\n");
    expect(done).toContain("==tres=={green}");
  });
});

describe("a broken highlight is looked for outside code and valid highlights", () => {
  it("leaves code alone", () => {
    const text = "a `====x{pink}` b";
    expect(penned(text, { from: 0, to: text.length }, "")).toBeNull();
  });

  it("leaves a valid highlight beside a stray tail alone", () => {
    const text = "==a=={pink} b{red} c";
    const at = text.indexOf("b");
    expect(penned(text, { from: at, to: at + 1 }, "")).toBeNull();
  });

  it.each([
    ["nothing", "", "Un caso: revisa la copia vieja quedó."],
    ["green", "=={green}", "Un caso: ==revisa la copia vieja=={green} quedó."],
  ])("mends it from inside the first word to past the brace with %s", (_, close, expected) => {
    const text = "Un caso: ====revisa la copia vieja{pink} quedó.";
    const one = { from: text.indexOf("revisa") + 1, to: text.indexOf("{pink}") + 2 };
    expect(pressed(text, one, close)?.text).toBe(expected);
  });
});

describe("a colour over the words on the header line of a callout", () => {
  const A = "> [!TIP] Lleva el rollo\n> y algo más";
  const first = A.indexOf("\n");

  it("highlights the words after the marker and leaves the marker alone", () => {
    expect(pressed(A, { from: 0, to: first }, "=={green}")?.text).toBe(
      "> [!TIP] ==Lleva el rollo=={green}\n> y algo más",
    );
  });

  it("highlights both lines when everything is chosen", () => {
    expect(pressed(A, { from: 0, to: A.length }, "=={green}")?.text).toBe(
      "> [!TIP] ==Lleva el rollo=={green}\n> ==y algo más=={green}",
    );
  });

  it("leaves a header that holds only the marker alone", () => {
    const only = "> [!TIP]\n> algo";
    expect(pressed(only, { from: 0, to: only.length }, "=={green}")?.text).toBe(
      "> [!TIP]\n> ==algo=={green}",
    );
  });
});

describe("a broken highlight mended over several lines", () => {
  const B = "uno ====texto{pink} dos\ntres cuatro";
  const C = "x ==a=={pink} y\n====b{red} z";

  it("mends it and highlights the other lines with a colour", () => {
    expect(pressed(B, { from: 0, to: B.length }, "=={green}")?.text).toBe(
      "uno ==texto=={green} dos\n==tres cuatro=={green}",
    );
  });

  it("mends it and takes it off with nothing", () => {
    expect(pressed(B, { from: 0, to: B.length }, "")?.text).toBe("uno texto dos\ntres cuatro");
  });

  it("takes off a valid highlight and a broken one together", () => {
    expect(pressed(C, { from: 0, to: C.length }, "")?.text).toBe("x a y\nb z");
  });
});
