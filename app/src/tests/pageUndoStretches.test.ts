import { describe, expect, it } from "vitest";
import { recorded, type Turn, type Turns, turnOf, turnsAnew } from "../ui/pageWriter";

// Keys typed at the end of a text, one every `gap` ms, as the page records them.
const typedAt = (turns: Turns, text: string, keys: string, start = 0, gap = 50) => {
  let now = text;
  let clock = start;
  for (const key of Array.from(keys)) {
    const turn: Turn = {
      from: now.length,
      removed: "",
      added: key,
      at: now.length,
      after: now.length + key.length,
      typed: clock,
    };
    recorded(turns, turn);
    now += key;
    clock += gap;
  }
  return now;
};

const steps = (turns: Turns) => turns.undone.map((turn) => turn.added);

describe("undo by short stretches", () => {
  it("ends a step after five words, so the sixth starts another", () => {
    const turns = turnsAnew();
    typedAt(turns, "", "uno dos tres cuatro cinco seis siete");
    expect(steps(turns)).toEqual(["uno dos tres cuatro cinco", " seis siete"]);
  });

  it("keeps four words and the start of a fifth in one step", () => {
    const turns = turnsAnew();
    typedAt(turns, "", "uno dos tres cuatro cinc");
    expect(steps(turns)).toEqual(["uno dos tres cuatro cinc"]);
  });

  it("ends a step at a comma, before the space after it", () => {
    const turns = turnsAnew();
    typedAt(turns, "", "Hola, mundo");
    expect(steps(turns)).toEqual(["Hola,", " mundo"]);
  });

  it("does not cut inside a word, and leaves the space after a stop to the next step", () => {
    const turns = turnsAnew();
    typedAt(turns, "", "Hola,");
    expect(steps(turns)).toEqual(["Hola,"]);
    typedAt(turns, "Hola,", " ");
    expect(steps(turns)).toEqual(["Hola,", " "]);
    const words = turnsAnew();
    typedAt(words, "", "palabra");
    expect(steps(words)).toEqual(["palabra"]);
  });

  it("ends a step on a pause of more than a second", () => {
    const turns = turnsAnew();
    const text = typedAt(turns, "", "hola", 0, 50);
    typedAt(turns, text, "ya", 150 + 1001, 50);
    expect(steps(turns)).toEqual(["hola", "ya"]);
    const close = turnsAnew();
    const kept = typedAt(close, "", "hola", 0, 50);
    typedAt(close, kept, "ya", 150 + 1000, 50);
    expect(steps(close)).toEqual(["holaya"]);
  });

  it("ends a step after a full-width stop", () => {
    const turns = turnsAnew();
    typedAt(turns, "", "你好，世界");
    expect(steps(turns)).toEqual(["你好，", "世界"]);
  });

  it("cuts unspaced text at twenty characters", () => {
    const turns = turnsAnew();
    typedAt(turns, "", "a".repeat(25));
    expect(steps(turns)).toEqual(["a".repeat(20), "a".repeat(5)]);
  });

  it("lets the rest of a word join a line begun under a block", () => {
    const turns = turnsAnew();
    turns.undone.push({ from: 4, removed: "", added: "\n\na", at: 4, after: 7, typed: 0 });
    typedAt(turns, "hola\n\na", "bc", 50);
    expect(steps(turns)).toEqual(["\n\nabc"]);
  });

  it("keeps an Enter step on its own", () => {
    for (const enter of ["\n\n", "\n- "]) {
      const turns = turnsAnew();
      turns.undone.push({
        from: 4,
        removed: "",
        added: enter,
        at: 4,
        after: 4 + enter.length,
        typed: 0,
      });
      typedAt(turns, `hola${enter}`, "b", 50);
      expect(steps(turns)).toEqual([enter, "b"]);
    }
    const before = turnsAnew();
    typedAt(before, "", "hola");
    recorded(before, { from: 4, removed: "", added: "\n\n", at: 4, after: 6, typed: 300 });
    expect(steps(before)).toEqual(["hola", "\n\n"]);
  });

  it("still joins keys deleted one after another", () => {
    const turns = turnsAnew();
    const text = "hola mundo";
    recorded(turns, { ...turnOf(text, "hola mund"), typed: 0 });
    recorded(turns, { ...turnOf("hola mund", "hola mun"), typed: 40 });
    recorded(turns, { ...turnOf("hola mun", "hola mu"), typed: 80 });
    expect(turns.undone).toHaveLength(1);
    expect(turns.undone[0].removed).toBe("ndo");
    expect(turns.undone[0].from).toBe(7);
  });
});
