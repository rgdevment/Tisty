import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { TreeRow } from "tisty-api";
import { beforeEach, describe, expect, it } from "vitest";
import { adopt } from "../src/locales";
import { hookState, treeOf } from "../src/rows";
import { docCard, folder, hook, hookLook, meter, row, state } from "./made";

const ROOT = join(__dirname, "..");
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
  });

const every = (rows: readonly TreeRow[]): TreeRow[] =>
  rows.flatMap((one) => [one, ...(one.rows ? every(one.rows) : [])]);

beforeEach(() => adopt("en"));

describe("what the manifest declares", () => {
  it("covers every section, action, state and note a row may name", () => {
    const rows = every(full());
    const sections = rows.flatMap((one) => (one.kind === "section" ? [one.id] : []));
    const actions = rows.flatMap((one) =>
      one.kind === "section" && one.add ? [one.add.action] : [],
    );
    const notes = rows.flatMap((one) => (one.kind === "doc" && one.note ? [one.note.id] : []));
    expect([...new Set(sections)].sort()).toEqual(ids(tree.sections).sort());
    expect([...new Set(actions)].sort()).toEqual(ids(tree.actions).sort());
    expect([...new Set(notes)].sort()).toEqual(ids(tree.notes).sort());
    const seen = { hook: hook("h"), look: hookLook({ state: "registered" }) };
    const warning = { slow: true, unchecked: 0, most: null, lastAt: null };
    const states = [
      hookState(seen),
      hookState({ ...seen, meter: meter({ warning }) }),
      hookState({ ...seen, look: null }),
      hookState({ ...seen, look: hookLook({ state: "waiting" }) }),
      hookState({ ...seen, hook: hook("h", { state: "away" }) }),
    ];
    expect(states.sort()).toEqual(ids(tree.states).sort());
  });

  it("runs a command for each action, titled in each language", () => {
    const commands = ids(contributes.commands).sort();
    const run = tree.actions.map((one: { command: string }) => one.command).sort();
    expect(run).toEqual(commands);
    for (const tongue of ["en", "es", "fr"]) {
      const said = JSON.parse(read(`locales/${tongue}.json`));
      expect(Object.keys(said.commands).sort(), tongue).toEqual(commands);
      if (tongue !== "en")
        expect(Object.keys(said.trees.agents.actions).sort(), tongue).toEqual(
          ids(tree.actions).sort(),
        );
    }
  });

  it("leaves to the person whether locked documents are read", () => {
    const locked = permissions.find((one: { id: string }) => one.id === "docs.locked");
    expect(locked.required).toBe(false);
  });
});

describe("the package built", () => {
  it.each(["manifest.json", "locales/en.json", "locales/es.json", "locales/fr.json"])(
    "carries %s as it is kept",
    (name) => expect(read(`package/${name}`)).toBe(read(name)),
  );
});
