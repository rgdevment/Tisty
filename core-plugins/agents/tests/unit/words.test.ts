import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join, sep } from "node:path";
import { describe, it } from "node:test";
import { fileURLToPath } from "node:url";
import spanish from "../../locales/es.json" with { type: "json" };
import french from "../../locales/fr.json" with { type: "json" };
import manifest from "../../manifest.json" with { type: "json" };
import { en } from "../../src/words/en.ts";
import { es } from "../../src/words/es.ts";
import { fr } from "../../src/words/fr.ts";

const holes = (text: string) => [...text.matchAll(/\{\{(\w+)\}\}/g)].map((one) => one[1]).sort();
const VOSEO =
  /(?<!\p{L})(vos|sos|tenés|podés|querés|sabés|hacés|decís|elegís|hacé|poné|mirá|fijate|andá|vení|tocá|probá|revisá|elegí tu|abrí tu|usá|dejá|guardá|aprobalo|abrilo|hacelo|quitalo)(?!\p{L})/iu;

const VOUS = /(?<!\p{L})(?!(?:chez|assez)(?!\p{L}))(vous|votre|vos|faites|\p{L}+ez)(?!\p{L})/iu;

const SOURCE = fileURLToPath(new URL("../../src", import.meta.url));
const source = readdirSync(SOURCE, { recursive: true, encoding: "utf8" })
  .filter((file) => file.endsWith(".ts") && !file.startsWith(`words${sep}`))
  .map((file) => readFileSync(join(SOURCE, file), "utf8"))
  .join("\n");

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
      assert.deepStrictEqual(keys(said), keys(en));
      for (const [key, text] of Object.entries(en))
        assert.deepStrictEqual([key, held(key, said[key])], [key, held(key, text)]);
    }
    for (const said of [en, es, fr])
      for (const [key, text] of Object.entries(said))
        assert.notDeepStrictEqual([key, text.trim()], [key, ""]);
  });

  it("are all said somewhere", () => {
    const named = Object.keys(en).map((key) => key.replace(/_(one|other)$/, ""));
    assert.deepStrictEqual(
      named.filter((name) => !source.includes(`"${name}"`)),
      [],
    );
  });

  it("speak to the person as «tu» in French", () => {
    for (const formal of ["Vous pouvez", "votre fichier", "vos règles", "Faites-le", "Ouvrez-le"])
      assert.match(formal, VOUS);
    assert.doesNotMatch("Ouvre ton fichier chez toi, tu l'as assez vu", VOUS);
    for (const text of [...texts(fr), ...texts(french)]) assert.doesNotMatch(text, VOUS);
  });

  it("speak to the person as «tú» in Spanish", () => {
    assert.equal(VOSEO.test("Mirá lo que podés hacer"), true);
    assert.equal(VOSEO.test("Después, además, mira lo que puedes hacer"), false);
    for (const text of [...texts(es), ...texts(spanish)]) assert.doesNotMatch(text, VOSEO);
  });
});

for (const [tongue, said] of [
  ["Spanish", spanish],
  ["French", french],
] as const) {
  describe(`the manifest in ${tongue}`, () => {
    const [tree] = manifest.contributes.trees;

    it("gives every permission its reason, and no reason to what is not asked", () => {
      assert.deepStrictEqual(keys(said.permissions), manifest.permissions.map(reasonKey).sort());
    });

    it("words every section, state, note, action, command and card", () => {
      const words = said.trees.agents;
      assert.deepStrictEqual(keys(said.trees), ids(manifest.contributes.trees));
      assert.deepStrictEqual(keys(words.sections), ids(tree.sections));
      assert.deepStrictEqual(keys(words.states), ids(tree.states));
      assert.deepStrictEqual(keys(words.notes), ids(tree.notes));
      assert.deepStrictEqual(keys(words.actions), ids(tree.actions));
      assert.deepStrictEqual(keys(said.commands), ids(manifest.contributes.commands));
      assert.deepStrictEqual(keys(said.cards), ids(manifest.contributes.cards));
      for (const text of texts(said)) assert.notEqual(text.trim(), "");
    });

    it("keeps the name in a note exactly where the manifest has it", () => {
      const notes = said.trees.agents.notes as Record<string, string>;
      for (const { id, title } of tree.notes)
        assert.deepStrictEqual([id, notes[id].match(/\{\w+\}/g)], [id, title.match(/\{\w+\}/g)]);
    });
  });
}
