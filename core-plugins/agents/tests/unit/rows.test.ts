import assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { AgentRow, HookLook, TreeRow } from "tisty-api";
import { fitting, hookState, type Seen, type SeenHook, treeOf } from "../../src/core/tree.ts";
import { docCard, folder, hook, hookLook, like, meter, row, state } from "../samples.ts";

const NONE = { rules: false, skills: false, hooks: false };
const ALL = { rules: true, skills: true, hooks: true };

const tree = (over: Partial<Seen> = {}) =>
  treeOf({
    state: state(),
    rows: [],
    hooks: [],
    folders: [],
    docs: [],
    home: null,
    makes: NONE,
    forAll: "All your agents",
    ...over,
  });

const sectionIn = (rows: readonly TreeRow[], id: string) =>
  rows.find((one) => one.kind === "section" && one.id === id) as
    | Extract<TreeRow, { kind: "section" }>
    | undefined;

const skill = (file: string, name: string, over: Partial<AgentRow> = {}) =>
  row(file, { kind: "skill", name, ...over });

const seenHook = (over: Partial<HookLook> = {}, stateOfIt = over.state ?? "registered") => ({
  hook: hook("h1", { state: stateOfIt }),
  look: hookLook({ state: "registered", ...over }),
});

describe("the skills of the sidebar", () => {
  it("puts the files of one skill under one row, its SKILL.md first and its label as the name", () => {
    const rows = [
      skill("extra", "tidy/notes.md", { label: "Notes", skill: "tidy" }),
      skill("head", "tidy/SKILL.md", { label: "Tidy up", skill: "tidy" }),
      skill("lone", "solo/SKILL.md", { label: "solo", skill: "solo" }),
    ];
    assert.deepStrictEqual(sectionIn(tree({ rows }), "skills")?.rows, [
      {
        kind: "group",
        name: "Tidy up",
        rows: [
          { kind: "doc", id: "head" },
          { kind: "doc", id: "extra" },
        ],
      },
      { kind: "doc", id: "lone", note: { id: "all" } },
      { kind: "tisty", row: "skill-readers" },
      { kind: "tisty", row: "skills-short" },
    ]);
  });

  it("names a skill in a category folder after its own folder, not the category", () => {
    const rows = [
      skill("extra", "writing/blog/notes.md", { label: "Notes", skill: "blog" }),
      skill("head", "writing/blog/SKILL.md", { label: "blog", skill: "blog" }),
    ];
    like(sectionIn(tree({ rows }), "skills")?.rows[0], {
      kind: "group",
      name: "blog",
      rows: [
        { kind: "doc", id: "head" },
        { kind: "doc", id: "extra" },
      ],
    });
  });

  it("notes whom each is for: all, the shared folder or one assistant", () => {
    const rows = (["global", "shared", "claude"] as const).map((level) =>
      skill(level, `${level}/SKILL.md`, { level }),
    );
    const notes = sectionIn(tree({ rows }), "skills")
      ?.rows.filter((one) => one.kind === "doc")
      .map((one) => (one as { note: object }).note);
    assert.deepStrictEqual(notes, [
      { id: "all" },
      { id: "shared" },
      { id: "only", name: "Claude" },
    ]);
  });

  it("keeps a name on one line and at most 100 characters long", () => {
    const long = `Two\nlines\t${"x".repeat(200)}`;
    const rows = [
      skill("head", "tidy/SKILL.md", { label: long, skill: "tidy" }),
      skill("extra", "tidy/more.md", { skill: "tidy" }),
    ];
    const [first] = sectionIn(tree({ rows }), "skills")?.rows ?? [];
    assert.equal((first as { name: string }).name, `Two lines ${"x".repeat(90)}`);
  });
});

describe("the rules and the + of each section", () => {
  it("puts each rule under its assistant, all of them first and then in Tisty's order", () => {
    const rows = [
      row("z", { level: "zed" }),
      row("g", { level: "gemini" }),
      row("c", { level: "claude" }),
      row("a"),
      row("mine", { everyone: false }),
    ];
    assert.deepStrictEqual(sectionIn(tree({ rows }), "rules")?.rows, [
      { kind: "group", name: "All your agents", rows: [{ kind: "doc", id: "a" }] },
      { kind: "group", name: "Claude", rows: [{ kind: "doc", id: "c" }] },
      { kind: "group", name: "Gemini", rows: [{ kind: "doc", id: "g" }] },
      { kind: "group", name: "zed", rows: [{ kind: "doc", id: "z" }] },
    ]);
  });

  it("offers a new rule for all first and then the assistants found, never Cursor", () => {
    const agents = ["cursor", "codex", "claude"].map((id) => ({ id, name: id, on: true }));
    const rules = sectionIn(tree({ state: state({ agents }), makes: ALL }), "rules");
    assert.deepStrictEqual(rules?.add, {
      action: "rule-new",
      choices: [
        { name: "All your agents", value: "global" },
        { name: "Claude", value: "claude" },
        { name: "Codex", value: "codex" },
      ],
    });
  });

  it("offers also an assistant that holds a rule though it was not found", () => {
    const rules = sectionIn(tree({ rows: [row("g", { level: "gemini" })], makes: ALL }), "rules");
    assert.deepStrictEqual(
      rules?.add?.choices?.map((one) => one.value),
      ["global", "gemini"],
    );
  });

  for (const [how, rows] of [
    ["with no rule of its own", []],
    ["though it holds a rule", [row("c", { level: "claude" })]],
  ] as const)
    it(`offers no new rule for a paused assistant, ${how}`, () => {
      const agents = [
        { id: "claude", name: "claude", on: false },
        { id: "codex", name: "codex", on: true },
      ];
      const seen = tree({ state: state({ agents }), rows, makes: ALL });
      assert.deepStrictEqual(
        sectionIn(seen, "rules")?.add?.choices?.map((one) => one.value),
        ["global", "codex"],
      );
    });

  it("offers to make a skill and a hook even with none, and nothing when it may not", () => {
    const made = tree({ makes: ALL });
    assert.deepStrictEqual(sectionIn(made, "skills"), {
      kind: "section",
      id: "skills",
      add: { action: "skill-new" },
      rows: [],
    });
    assert.deepStrictEqual(sectionIn(made, "hooks")?.add, { action: "hook-new" });
    assert.deepStrictEqual(tree({ makes: ALL, home: "mine" }).at(-1), {
      kind: "folder",
      id: "mine",
      rows: [{ kind: "section", id: "skills", add: { action: "skill-new-here" }, rows: [] }],
    });
    assert.deepStrictEqual(tree(), [{ kind: "tisty", row: "tisty-own" }]);
  });
});

describe("the hooks of the sidebar", () => {
  it("leaves out those of another computer", () => {
    const hooks: SeenHook[] = [
      { hook: hook("here"), look: hookLook({ state: "registered" }) },
      { hook: hook("there", { state: "elsewhere" }), look: null },
    ];
    assert.deepStrictEqual(sectionIn(tree({ hooks }), "hooks")?.rows, [
      { kind: "doc", id: "here", state: "hook-on" },
    ]);
  });

  it("says a hook that cannot be registered does not run here", () => {
    for (const one of ["not-agreed", "placed-by-agent", "away", "elsewhere"] as const)
      assert.equal(hookState(seenHook({}, one)), "hook-off");
  });

  it("says something failed when it cannot be read, was lost or runs a copy that is gone", () => {
    assert.equal(hookState({ hook: hook("h1"), look: null }), "hook-failed");
    assert.equal(hookState(seenHook({ kept: false })), "hook-failed");
    assert.equal(hookState(seenHook({ state: "changed", kept: false })), "hook-failed");
    assert.equal(
      hookState(
        seenHook({ distros: [{ id: "{u}", name: "Ubuntu", state: "changed", kept: false }] }),
      ),
      "hook-failed",
    );
  });

  it("is never green while an assistant that is here does not run it", () => {
    const [there] = hookLook().places;
    assert.ok(there);
    for (const state of [
      "would-override",
      "apart",
      "unread",
      "puzzling",
      "linked",
      "missing",
      "astray",
    ] as const) {
      const amiss = { ...there, agent: "factory", name: "Factory Droid", state };
      assert.equal(hookState(seenHook({ places: [amiss] })), "hook-failed", state);
      assert.equal(hookState(seenHook({ places: [there, amiss] })), "hook-failed", state);
    }
  });

  it("says it does not run here when none of its assistants is, and stays green when only some are not", () => {
    const [there] = hookLook().places;
    assert.ok(there);
    for (const state of ["not-installed", "no-moment"] as const) {
      const absent = { ...there, agent: "cursor", name: "Cursor", state };
      assert.equal(hookState(seenHook({ places: [absent] })), "hook-off", state);
      assert.equal(hookState(seenHook({ places: [there, absent] })), "hook-on", state);
    }
    assert.equal(hookState(seenHook({ places: [] })), "hook-off", "Tisty finds none of them");
  });

  it("says it waits while here or in a distro it is not registered", () => {
    assert.equal(hookState(seenHook({ state: "waiting" })), "hook-waits");
    assert.equal(hookState(seenHook({ state: "changed" })), "hook-waits");
    assert.equal(
      hookState(seenHook({ distros: [{ id: "{u}", name: "U", state: "waiting", kept: true }] })),
      "hook-waits",
    );
  });

  it("says it does not run while the agents' door is closed, whatever else it says", () => {
    const doorOpen = false;
    const lost = [{ id: "{u}", name: "U", state: "changed" as const, kept: false }];
    const warning = { slow: true, unchecked: 0, most: null, lastAt: null };
    for (const one of [
      seenHook({ doorOpen }),
      seenHook({ doorOpen, state: "waiting" }),
      seenHook({ doorOpen, kept: false }),
      seenHook({ doorOpen, distros: lost }),
      { ...seenHook({ doorOpen }), meter: meter({ warning }) },
    ])
      assert.equal(hookState(one), "hook-off");
  });

  it("says it warns or is on once registered everywhere", () => {
    const warning = { slow: true, unchecked: 0, most: null, lastAt: null };
    assert.equal(hookState({ ...seenHook(), meter: meter({ warning }) }), "hook-warns");
    assert.equal(hookState({ ...seenHook(), meter: meter() }), "hook-on");
    assert.equal(hookState(seenHook()), "hook-on");
  });
});

describe("the folders of the sidebar", () => {
  it("puts what is for everyone inside Global, and loose when there is none", () => {
    const rows = [row("a")];
    const folders = [folder("g", "root", "Global"), folder("deep", "other", "Global")];
    const [inside] = tree({ rows, folders });
    like(inside, {
      kind: "folder",
      id: "g",
      rows: [
        { kind: "section", id: "rules" },
        { kind: "tisty", row: "tisty-own" },
      ],
    });
    like(tree({ rows, folders: [folders[1]] })[0], {
      kind: "section",
      id: "rules",
    });
  });

  it("gives this computer its skills and, under rules and memory, the folders of the assistants", () => {
    const rows = [
      skill("s", "tidy/SKILL.md", { everyone: false, skill: "tidy" }),
      row("loose", { everyone: false }),
      row("guard", { everyone: false, kind: "hook" }),
    ];
    const folders = [
      folder("claude", "mine"),
      folder("only-skills", "mine"),
      folder("nested", "only-skills"),
      folder("empty", "mine"),
      folder("elsewhere", "root"),
    ];
    const docs = [
      docCard("s", "nested"),
      docCard("note", "claude"),
      docCard("loose", "mine"),
      docCard("guard", "mine"),
    ];
    assert.deepStrictEqual(tree({ rows, folders, docs, home: "mine" }).at(-1), {
      kind: "folder",
      id: "mine",
      rows: [
        {
          kind: "section",
          id: "skills",
          rows: [
            { kind: "tisty", row: "skills-unused" },
            { kind: "doc", id: "s", note: { id: "all" } },
          ],
        },
        {
          kind: "section",
          id: "rules-memory",
          rows: [
            { kind: "folder", id: "claude", rows: [] },
            { kind: "folder", id: "empty", rows: [] },
            { kind: "doc", id: "loose" },
          ],
        },
      ],
    });
  });

  it("keeps apart the files of one skill kept in two folders", () => {
    const rows = ["a", "b"].map((file) => skill(file, `tidy/${file}.md`, { skill: "tidy" }));
    const docs = [docCard("a", "claude"), docCard("b", "codex")];
    assert.deepStrictEqual(sectionIn(tree({ rows, docs }), "skills")?.rows.slice(0, 2), [
      { kind: "doc", id: "a", note: { id: "all" } },
      { kind: "doc", id: "b", note: { id: "all" } },
    ]);
  });

  it("draws nothing of this computer when its folder is unknown or holds nothing", () => {
    assert.deepStrictEqual(tree({ home: "mine" }), [{ kind: "tisty", row: "tisty-own" }]);
    assert.deepStrictEqual(tree({ folders: [folder("claude", "mine")] }), [
      { kind: "tisty", row: "tisty-own" },
    ]);
  });
});

describe("how much Tisty takes at once", () => {
  const docs = (many: number, wide = 1): TreeRow[] =>
    Array.from({ length: many }, (_, at) => ({ kind: "doc", id: `${at}`.padStart(wide, "0") }));
  const count = (rows: readonly TreeRow[]): number =>
    rows.reduce((sum, one) => sum + 1 + (one.rows ? count(one.rows) : 0), 0);

  it("cuts at 500 rows, counting those inside others", () => {
    assert.equal(fitting(docs(600)).length, 500);
    const nested: TreeRow[] = [
      { kind: "section", id: "rules", rows: docs(600) },
      { kind: "doc", id: "after" },
    ];
    assert.equal(count(fitting(nested)), 500);
    assert.equal(fitting(nested).length, 1);
  });

  it("cuts further until it weighs at most 64 KB", () => {
    const kept = fitting(docs(400, 300));
    assert.equal(kept.length, 125);
    assert.ok(new TextEncoder().encode(JSON.stringify(kept)).length <= 64 * 1024);
  });
});
