import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, it } from "node:test";
import type { TreeRow } from "tisty-api";
import { hookState, treeOf } from "../../src/core/tree.ts";
import { docCard, folder, hook, hookLook, meter, row, state } from "../samples.ts";

const ROOT = join(import.meta.dirname, "..", "..");
const read = (path: string) => readFileSync(join(ROOT, path), "utf8");
const { contributes, permissions } = JSON.parse(read("manifest.json"));
const [tree] = contributes.trees;
const ids = (all: readonly { id: string }[]) => all.map((one) => one.id);

const KINDS = ["rule", "skill", "hook"] as const;
const levelsOf = (kind: string) => ["global", "claude", kind === "skill" ? "shared" : "codex"];
const full = () =>
  treeOf({
    state: state({ home: "mine" }),
    rows: KINDS.flatMap((kind) =>
      levelsOf(kind).flatMap((level) => [
        row(`${kind}-${level}`, { kind, level }),
        row(`${kind}-${level}-here`, { kind, level, everyone: false }),
      ]),
    ),
    hooks: [{ hook: hook("guard"), look: hookLook({ state: "registered" }) }],
    folders: [folder("g", "root", "Global"), folder("mine", "root"), folder("claude", "mine")],
    docs: KINDS.flatMap((kind) =>
      levelsOf(kind).map((level) => docCard(`${kind}-${level}-here`, "mine")),
    ),
    home: "mine",
    makes: { rules: true, skills: true, hooks: true },
    forAll: "All your agents",
  });

const every = (rows: readonly TreeRow[]): TreeRow[] =>
  rows.flatMap((one) => [one, ...(one.rows ? every(one.rows) : [])]);

describe("what the manifest declares", () => {
  it("covers every section, action, state and note a row may name", () => {
    const rows = every(full());
    const sections = rows.flatMap((one) => (one.kind === "section" ? [one.id] : []));
    const actions = rows.flatMap((one) =>
      one.kind === "section" && one.add ? [one.add.action] : [],
    );
    const notes = rows.flatMap((one) => (one.kind === "doc" && one.note ? [one.note.id] : []));
    assert.deepStrictEqual([...new Set(sections)].sort(), ids(tree.sections).sort());
    assert.deepStrictEqual([...new Set(actions)].sort(), ids(tree.actions).sort());
    assert.deepStrictEqual([...new Set(notes)].sort(), ids(tree.notes).sort());
    const seen = { hook: hook("h"), look: hookLook({ state: "registered" }) };
    const warning = { slow: true, unchecked: 0, most: null, lastAt: null };
    const states = [
      hookState(seen),
      hookState({ ...seen, meter: meter({ warning }) }),
      hookState({ ...seen, look: null }),
      hookState({ ...seen, look: hookLook({ state: "waiting" }) }),
      hookState({ ...seen, hook: hook("h", { state: "away" }) }),
    ];
    assert.deepStrictEqual(states.sort(), ids(tree.states).sort());
  });

  it("runs a command for each action, titled in each language", () => {
    const commands = ids(contributes.commands).sort();
    const run = tree.actions.map((one: { command: string }) => one.command).sort();
    assert.deepStrictEqual(run, commands);
    for (const tongue of ["en", "es", "fr"]) {
      const said = JSON.parse(read(`locales/${tongue}.json`));
      assert.deepStrictEqual(Object.keys(said.commands).sort(), commands, tongue);
      if (tongue !== "en")
        assert.deepStrictEqual(
          Object.keys(said.trees.agents.actions).sort(),
          ids(tree.actions).sort(),
          tongue,
        );
    }
  });

  it("leaves to the person whether locked documents are read", () => {
    const locked = permissions.find((one: { id: string }) => one.id === "docs.locked");
    assert.equal(locked.required, false);
  });
});

describe("the package built", () => {
  for (const name of ["manifest.json", "locales/en.json", "locales/es.json", "locales/fr.json"])
    it(`carries ${name} as it is kept`, () => assert.equal(read(`package/${name}`), read(name)));
});
