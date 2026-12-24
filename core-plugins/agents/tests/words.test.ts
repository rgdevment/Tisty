import { describe, expect, it } from "vitest";
import spanish from "../locales/es.json";
import french from "../locales/fr.json";
import manifest from "../manifest.json";
import en from "../src/words/en.json";
import es from "../src/words/es.json";
import fr from "../src/words/fr.json";

const holes = (text: string) => [...text.matchAll(/\{\{(\w+)\}\}/g)].map((one) => one[1]).sort();
const VOSEO =
  /(?<!\p{L})(vos|sos|tenés|podés|querés|sabés|hacés|decís|elegís|hacé|poné|mirá|fijate|andá|vení|tocá|probá|revisá|elegí tu|abrí tu|usá|dejá|guardá|aprobalo|abrilo|hacelo|quitalo)(?!\p{L})/iu;

const held = (key: string, text: string) =>
  holes(text).filter((name) => !(key.endsWith("_one") && name === "count"));

const reasonKey = (one: { id: string; event?: string }) =>
  manifest.permissions.filter((other) => other.id === one.id).length > 1
    ? `${one.id} event:${one.event}`
    : one.id;

const ids = (list: readonly { id: string }[]) => list.map((one) => one.id).sort();
const keys = (said: object) => Object.keys(said).sort();
const texts = (said: unknown): string[] =>
  typeof said === "string" ? [said] : Object.values(said as object).flatMap(texts);

describe("the words of the card and the sidebar", () => {
  it("are the same ones in the three languages, with the same holes and none empty", () => {
    for (const said of [es, fr] as Record<string, string>[]) {
      expect(keys(said)).toEqual(keys(en));
      for (const [key, text] of Object.entries(en))
        expect([key, held(key, said[key])]).toEqual([key, held(key, text)]);
    }
    for (const said of [en, es, fr])
      for (const [key, text] of Object.entries(said))
        expect([key, text.trim()]).not.toEqual([key, ""]);
  });

  it("speak to the person as «tú» in Spanish", () => {
    expect(VOSEO.test("Mirá lo que podés hacer")).toBe(true);
    expect(VOSEO.test("Después, además, mira lo que puedes hacer")).toBe(false);
    for (const text of [...texts(es), ...texts(spanish)]) expect(text).not.toMatch(VOSEO);
  });
});

describe.each([
  ["Spanish", spanish],
  ["French", french],
])("the manifest in %s", (_, said) => {
  const [tree] = manifest.contributes.trees;

  it("gives every permission its reason, and no reason to what is not asked", () => {
    expect(keys(said.permissions)).toEqual(manifest.permissions.map(reasonKey).sort());
  });

  it("words every section, state, note, action, command and card", () => {
    const words = said.trees.agents;
    expect(keys(said.trees)).toEqual(ids(manifest.contributes.trees));
    expect(keys(words.sections)).toEqual(ids(tree.sections));
    expect(keys(words.states)).toEqual(ids(tree.states));
    expect(keys(words.notes)).toEqual(ids(tree.notes));
    expect(keys(words.actions)).toEqual(ids(tree.actions));
    expect(keys(said.commands)).toEqual(ids(manifest.contributes.commands));
    expect(keys(said.cards)).toEqual(ids(manifest.contributes.cards));
    for (const text of texts(said)) expect(text.trim()).not.toBe("");
  });

  it("keeps the name in a note exactly where the manifest has it", () => {
    const notes = said.trees.agents.notes as Record<string, string>;
    for (const { id, title } of tree.notes)
      expect([id, notes[id].match(/\{\w+\}/g)]).toEqual([id, title.match(/\{\w+\}/g)]);
  });
});
