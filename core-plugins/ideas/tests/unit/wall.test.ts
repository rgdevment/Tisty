import assert from "node:assert/strict";
import { test } from "node:test";
import { notesOf } from "../../src/core/board.ts";
import { born, carried, left, wallOf } from "../../src/core/wall.ts";
import { idea, wall } from "../ideas.ts";

const SAME = "2026-12-20 09:30 · teal";
const BODY = wall(idea(SAME, "One"), idea("2026-12-21 09:30 · red", "Two"), idea(SAME, "Three"));
const texts = (body: string) => notesOf(body).map(({ text }) => text);

test("the newest hangs first, and two with one heading are told apart", () => {
  const { hung, notes } = wallOf(BODY);
  assert.deepEqual(
    notes.map(({ text }) => text),
    ["One", "Two", "Three"],
  );
  assert.deepEqual(
    hung.map(({ note, key }) => [note.text, key.slice(-2)]),
    [
      ["Three", "#1"],
      ["Two", "#0"],
      ["One", "#0"],
    ],
  );
});

test("one taken to the place of another leaves the sheet in that order", () => {
  const { hung } = wallOf(BODY);
  assert.deepEqual(texts(carried(hung, 0, 2)?.(BODY) ?? ""), ["Three", "One", "Two"]);
});

test("one taken nowhere, or past the ends, changes nothing", () => {
  const { hung } = wallOf(BODY);
  for (const to of [1, -1, 3]) assert.equal(carried(hung, 1, to), null);
});

test("a new idea is empty, goes last on the sheet, and hangs by the key it was told", () => {
  const { key, change } = born(BODY, notesOf(BODY));
  const { hung } = wallOf(change(BODY) ?? "");
  assert.equal(hung[0]?.key, key);
  assert.equal(hung[0]?.note.text, "");
  assert.equal(hung.length, 4);
});

test("an idea left with other words changes, and one left as it was does not", () => {
  const [three] = wallOf(BODY).hung;
  assert.ok(three);
  assert.equal(left(three, "Three", false), null);
  assert.deepEqual(texts(left(three, "Four", false)?.(BODY) ?? ""), ["One", "Two", "Four"]);
});

test("only a new one goes when it is left empty", () => {
  const [three] = wallOf(BODY).hung;
  assert.ok(three);
  assert.deepEqual(texts(left(three, "", true)?.(BODY) ?? ""), ["One", "Two"]);
  assert.deepEqual(texts(left(three, "", false)?.(BODY) ?? ""), ["One", "Two", ""]);
});
