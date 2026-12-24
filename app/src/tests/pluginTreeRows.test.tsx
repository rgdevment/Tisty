import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import type { TreeRow } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { AGENTS_ICON, AGENTS_NAME, type AgentRow } from "../agentsSync";
import type { OpenPlugin } from "../api/pluginOpened";
import type { TreeStanding } from "../api/pluginTrees";
import type { Filed, Folded, Papers, Wired } from "../core";
import { hide, showAll } from "../hiding";
import { adopt, fill } from "../locales";
import { setOpen, setRunner } from "../plugins/host";
import { readTrees } from "../plugins/trees";
import Tree from "../ui/Tree";

const ipc = vi.hoisted(() => ({
  rows: [] as unknown[],
  trees: [] as unknown[],
  calls: [] as string[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    ipc.calls.push(cmd);
    if (cmd === "plugin_trees") return Promise.resolve(ipc.trees);
    if (cmd === "places_rules") {
      const open = { makes: ["doc"], pages: true, moves: true, copies: true };
      return Promise.resolve({ plain: open, agents: open, ideas: open, diary: open });
    }
    if (cmd === "agents_rows") return Promise.resolve(ipc.rows);
    if (cmd === "agents_tisty_skills")
      return Promise.resolve({ version: "1", on: true, leftover: [], skills: [], landing: [] });
    if (cmd === "agents_state")
      return Promise.resolve({
        folder: "A",
        held: 1,
        consented: true,
        allOn: true,
        assistants: [],
      });
    return Promise.resolve(cmd.startsWith("doc_") || cmd === "agent_hook_look" ? null : []);
  },
}));

vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  PICK_UP_AND_RELAY: false,
  PHONE_JOINING: false,
  PLUGINS: true,
}));

const folder = (id: string, name: string, parent: string | null, more: Partial<Folded> = {}) =>
  ({
    id,
    name,
    parent,
    icon: null,
    color: null,
    holds: 1,
    archived: false,
    away: false,
    ...more,
  }) as Folded;

const doc = (id: string, title: string, at: string, more: Partial<Filed> = {}): Filed => ({
  id,
  file: `f-${id}`,
  title,
  folder: at,
  archived: false,
  away: false,
  wrote: "2026-11-19T10:00:00Z",
  ...more,
});

const mine = { mine: true, room: true };
const FOLDERS = [
  folder("A", AGENTS_NAME, null, { icon: AGENTS_ICON }),
  folder("G", "Global", "A"),
  folder("C", "Claude", "A"),
  folder("M", "desk", "A", { agents: { computer: "Desk", mine: true, room: false } }),
  folder("MC", "Claude", "M", { agents: mine }),
  folder("O", "lap", "A", { agents: { computer: "Laptop", mine: false, room: false } }),
];

const row = (id: string, kind: AgentRow["kind"], level: string, name: string): AgentRow => ({
  file: `f-${id}`,
  everyone: true,
  kind,
  level,
  name,
  label: name.split("/").pop()?.replace(".md", "") ?? name,
  skill: null,
});

const skill = (id: string, level: string, name: string, everyone = true): AgentRow => ({
  ...row(id, "skill", level, name),
  everyone,
  label: name.split("/")[0],
  skill: name.split("/")[0],
});

const ROWS = [
  skill("s1", "global", "solo/SKILL.md"),
  skill("s2", "claude", "pr/SKILL.md"),
  skill("s3", "claude", "pr/run.md"),
  row("r1", "rule", "claude", "rules/hours.md"),
  row("r2", "rule", "global", "rules/all.md"),
  row("h1", "hook", "claude", "hooks/guard.md"),
  { ...row("m1", "rule", "claude", "rules/here.md"), everyone: false },
  { ...row("m2", "memory", "claude", "memory/facts.md"), everyone: false },
  skill("m3", "claude", "local/SKILL.md", false),
  { ...row("o1", "rule", "claude", "rules/there.md"), everyone: false },
];

const DOCS = [
  doc("s1", "raw solo", "G"),
  doc("s2", "raw pr", "G"),
  doc("s3", "raw pr run", "G"),
  doc("r1", "raw hours", "C"),
  doc("r2", "raw all", "G"),
  doc("h1", "raw guard", "G"),
  doc("m1", "raw here", "MC"),
  doc("m2", "raw facts", "MC"),
  doc("m3", "raw local", "MC"),
  doc("o1", "raw there", "O"),
];

const PAPERS: Papers = { folders: FOLDERS, docs: DOCS };

const SECTIONS = {
  skills: "Skills",
  rules: "Rules",
  hooks: "Hooks",
  "rules-memory": "Rules and memory",
  rule: "Rules",
  memory: "Memory",
};

const PLUGIN: OpenPlugin = {
  id: "agents",
  name: "Agents",
  provenance: "reviewedToChangeTisty",
  granted: ["ui.trees", "ui.commands"],
  contributes: {
    commands: [
      { id: "rule-new", title: "New rule" },
      { id: "skill-new", title: "New skill" },
    ],
    views: [],
    bars: [],
    blocks: [],
    trees: [
      {
        id: "agents",
        root: "agents",
        sections: Object.entries(SECTIONS).map(([id, title]) => ({ id, title })),
        states: [{ id: "synced", title: "Up to date", tone: "ok" }],
        notes: [
          { id: "only", title: "only {name}" },
          { id: "all", title: "all" },
        ],
        actions: [
          { id: "new-rule", title: "New rule", command: "rule-new" },
          { id: "new-skill", title: "New skill", command: "skill-new" },
        ],
      },
    ],
  },
};

const d = (id: string): TreeRow => ({ kind: "doc", id: `f-${id}` });

const AS_TODAY: TreeRow[] = [
  {
    kind: "folder",
    id: "G",
    rows: [
      {
        kind: "section",
        id: "skills",
        add: { action: "new-skill" },
        rows: [
          { kind: "doc", id: "f-s1", note: { id: "all" } },
          { kind: "group", name: "pr", rows: [d("s2"), d("s3")] },
          { kind: "tisty", row: "skill-readers" },
          { kind: "tisty", row: "skills-short" },
        ],
      },
      {
        kind: "section",
        id: "rules",
        rows: [
          { kind: "group", name: "All your agents", rows: [d("r2")] },
          { kind: "group", name: "Claude", rows: [d("r1")] },
        ],
      },
      { kind: "section", id: "hooks", rows: [d("h1")] },
      { kind: "tisty", row: "tisty-own" },
    ],
  },
  {
    kind: "folder",
    id: "M",
    rows: [
      {
        kind: "section",
        id: "skills",
        add: { action: "new-skill" },
        rows: [
          { kind: "tisty", row: "skills-unused" },
          { kind: "doc", id: "f-m3", note: { id: "only", name: "Claude" } },
        ],
      },
      {
        kind: "section",
        id: "rules-memory",
        rows: [
          {
            kind: "folder",
            id: "MC",
            rows: [
              { kind: "section", id: "rule", rows: [d("m1")] },
              { kind: "section", id: "memory", rows: [d("m2")] },
            ],
          },
        ],
      },
    ],
  },
  { kind: "folder", id: "O", rows: [d("o1")] },
];

const show = (rows: readonly TreeRow[], more: Partial<TreeStanding> = {}) => {
  ipc.trees = [{ plugin: "agents", tree: "agents", root: "agents", rows, unsure: [], ...more }];
  return act(() => readTrees());
};

const claude: Wired = {
  id: "claude",
  name: "Claude",
  at: "/c",
  wired: true,
  astray: false,
  maybe: false,
  byHand: false,
  manual: { file: "c.json", snippet: "{}" },
  hooks: { on: true, at: "/c/hooks.json" },
};

const drawn = async (papers: Papers = PAPERS, more: Partial<Parameters<typeof Tree>[0]> = {}) => {
  const view = render(
    <Tree
      papers={papers}
      onOpen={vi.fn()}
      onFile={vi.fn()}
      onHooks={vi.fn()}
      onNewSkill={vi.fn()}
      agents={[claude]}
      unfolded
      {...more}
    />,
  );
  await screen.findByRole("button", { name: "hours" });
  return view;
};

const only = (id: string) => document.querySelectorAll(`[data-row="${id}"]`);

const byRow = (id: string) => {
  const [one] = only(id);
  if (!(one instanceof HTMLElement)) throw new Error(`no row ${id}`);
  return one;
};

// What the eye and a screen reader get: the marks for dragging and for walking are not in it.
const seen = (box: Element): string => {
  const copy = box.cloneNode(true) as Element;
  for (const one of copy.querySelectorAll("*")) {
    const said = [...one.attributes].map(({ name, value }) => [name, value]).sort();
    for (const [name] of said) one.removeAttribute(name);
    for (const [name, value] of said)
      if (!/^(id|tabindex|aria-controls|data-.*)$/.test(name))
        one.setAttribute(name, value.trim().split(/\s+/).join(" "));
  }
  return copy.innerHTML.replace(/></g, ">\n<");
};

const runner = vi.fn(() => Promise.resolve(null));

beforeEach(() => {
  adopt("en");
  showAll();
  document.elementFromPoint = () => null;
  ipc.rows = ROWS;
  ipc.trees = [];
  ipc.calls = [];
  runner.mockClear();
  setRunner(runner);
  setOpen([PLUGIN]);
});

afterEach(async () => {
  cleanup();
  ipc.trees = [];
  await readTrees();
  setRunner(null);
  setOpen(null);
});

describe("the rows of a plugin in the folder of Agents", () => {
  it.each([
    ["a community plugin say whose they are, once", "listed", 1],
    ["one of Tisty's own do not say it", "reviewedToChangeTisty", 0],
  ] as const)("of %s", async (_what, provenance, times) => {
    setOpen([{ ...PLUGIN, provenance }]);
    await show(AS_TODAY);
    await drawn();
    await screen.findByText("Skills and hooks");

    expect(screen.queryAllByText(fill("pluginSheetBy", "Agents"))).toHaveLength(times);
  });

  it("look as the sidebar does today when the plugin says what Tisty drew", async () => {
    const native = await drawn();
    await screen.findByText("Skills and hooks");
    const before = seen(native.container);
    cleanup();

    await show(AS_TODAY);
    const theirs = await drawn();
    await screen.findByText("Skills and hooks");
    expect(theirs.container.querySelector("[data-drop-lights]")).not.toBeNull();
    expect(seen(theirs.container)).toBe(before);
  });

  it("puts at the end, and never hides, every document no row names", async () => {
    await show([{ kind: "section", id: "rules", rows: [d("r1")] }]);
    await drawn();
    for (const one of DOCS) expect(only(one.id), one.title).toHaveLength(1);
    const last = byRow("s1");
    expect(
      byRow("r1").compareDocumentPosition(last) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
  });

  it("keeps what is left of a folder inside it, after what the plugin put there", async () => {
    await show([{ kind: "folder", id: "G", rows: [d("r2")] }]);
    await drawn();
    const inside = document.getElementById("holds-G") as HTMLElement;
    const names = [...inside.querySelectorAll("[data-row]")].map((one) =>
      one.getAttribute("data-row"),
    );
    expect(names[0]).toBe("r2");
    expect(names).toEqual(expect.arrayContaining(["s1", "h1"]));
  });

  it("draws once a document said twice, and skips one it does not know", async () => {
    await show([d("r1"), { kind: "group", name: "Claude", rows: [d("r1")] }, d("gone")]);
    await drawn();
    expect(only("r1")).toHaveLength(1);
    expect(screen.queryByText("gone")).toBeNull();
  });

  it("leaves out a folder whose documents all went elsewhere, and keeps an empty one", async () => {
    const papers = { ...PAPERS, folders: [...FOLDERS, folder("E", "Empty", "A")] };
    await show([d("r1")]);
    await drawn(papers);
    expect(only("C")).toHaveLength(0);
    expect(only("E")).toHaveLength(1);
  });

  it("keeps its sections apart from those Tisty draws for what it left out", async () => {
    const newer = doc("m4", "raw newer", "MC");
    ipc.rows = [...ROWS, { ...row("m4", "memory", "claude", "memory/newer.md"), everyone: false }];
    await show([
      { kind: "folder", id: "MC", rows: [{ kind: "section", id: "memory", rows: [d("m2")] }] },
      { kind: "folder", id: "M", rows: [] },
    ]);
    await drawn({ ...PAPERS, docs: [...DOCS, newer] });
    await waitFor(() => expect(only("section:MC:memory")).toHaveLength(1));
    const all = [...document.querySelectorAll("[data-row]")].map((one) =>
      one.getAttribute("data-row"),
    );
    expect(all).toContain("section:MC:plugin:memory");
    expect(new Set(all).size).toBe(all.length);
  });

  it("keeps out a folder the person hid, though a row names it", async () => {
    hide("M");
    await show([d("r1"), { kind: "folder", id: "M", rows: [d("m1")] }]);
    const folds = {
      opened: new Set(["A", "C", "G", "M", "MC"]),
      setOpened: vi.fn(),
      spread: new Set<string>(),
      setSpread: vi.fn(),
      shut: new Set<string>(),
      setShut: vi.fn(),
    };
    await drawn(PAPERS, { unfolded: false, folds });
    expect(only("r1")).toHaveLength(1);
    expect(only("M")).toHaveLength(0);
    expect(only("m1")).toHaveLength(0);
  });

  it("says how a document stands, and that it is not confirmed once it changed", async () => {
    const rows: TreeRow[] = [
      { kind: "doc", id: "f-r1", state: "synced", note: { id: "only", name: "Claude" } },
    ];
    await show(rows);
    await drawn();
    const dot = screen.getByRole("img", { name: "Up to date" });
    expect(dot.dataset.dot).toBe("ok");
    expect(byRow("r1").textContent).toContain("only Claude");

    await show(rows, { unsure: ["f-r1"] });
    expect(screen.queryByRole("img", { name: "Up to date" })).toBeNull();
    expect(screen.getByRole("img", { name: /^Not confirmed/ }).dataset.dot).toBe("off");
  });

  it("puts a name with $ signs as it comes", async () => {
    await show([{ kind: "doc", id: "f-r1", note: { id: "only", name: "$& $1" } }]);
    await drawn();
    expect(byRow("r1").textContent).toContain("only $& $1");
  });

  it("asks Rust again when the documents change", async () => {
    await show([d("r1")]);
    const view = await drawn();
    const before = ipc.calls.filter((one) => one === "plugin_trees").length;
    view.rerender(
      <Tree papers={{ ...PAPERS }} onOpen={vi.fn()} onFile={vi.fn()} unfolded onHooks={vi.fn()} />,
    );
    await waitFor(() =>
      expect(ipc.calls.filter((one) => one === "plugin_trees").length).toBe(before + 1),
    );
  });

  it("goes back to Tisty's own rows when the plugin leaves", async () => {
    await show([{ kind: "section", id: "memory", rows: [d("r1")] }]);
    await drawn();
    expect(only("section:G:skills")).toHaveLength(0);
    act(() => setOpen([]));
    expect(only("section:G:skills")).toHaveLength(1);
    expect(only("section:A:plugin:memory")).toHaveLength(0);
  });

  it("takes no row without its permission, whatever Rust still says", async () => {
    setOpen([{ ...PLUGIN, granted: [] }]);
    await show([{ kind: "section", id: "memory", rows: [d("r1")] }]);
    await drawn();
    expect(only("section:G:skills")).toHaveLength(1);
    expect(only("section:A:plugin:memory")).toHaveLength(0);
  });

  it("speaks the person's language in every word it declares", async () => {
    setOpen([
      {
        ...PLUGIN,
        locales: {
          es: {
            trees: {
              agents: {
                sections: { rules: "Reglas" },
                states: { synced: "Al día" },
                notes: { only: "solo {name}" },
                actions: { "new-rule": "Nueva regla" },
              },
            },
          },
        },
      },
    ]);
    act(() => adopt("es"));
    await show([
      {
        kind: "section",
        id: "rules",
        add: { action: "new-rule" },
        rows: [{ kind: "doc", id: "f-r1", state: "synced", note: { id: "only", name: "Claude" } }],
      },
    ]);
    await drawn();
    expect(screen.getByRole("button", { name: "Nueva regla" })).toBeTruthy();
    expect(screen.getByRole("img", { name: "Al día" })).toBeTruthy();
    expect(byRow("r1").textContent).toContain("solo Claude");
    expect(document.querySelector('[data-row="section:A:plugin:rules"]')?.textContent).toBe(
      "Reglas",
    );
  });
});

describe("the + of a section a plugin put there", () => {
  const rules = (choices?: { name: string; value: string }[]): TreeRow[] => [
    { kind: "section", id: "rules", add: { action: "new-rule", choices }, rows: [d("r1")] },
  ];

  it("runs its command at once when there is nothing to choose", async () => {
    await show(rules());
    await drawn();
    fireEvent.click(screen.getByRole("button", { name: "New rule" }));
    expect(runner).toHaveBeenCalledWith("agents", { command: "rule-new" });
  });

  it("says the only option there is and takes it", async () => {
    await show(rules([{ name: "Claude", value: "claude" }]));
    await drawn();
    fireEvent.click(screen.getByRole("button", { name: "New rule · Claude" }));
    expect(runner).toHaveBeenCalledWith("agents", { command: "rule-new", choice: "claude" });
  });

  it("opens a menu of Tisty's and hands the one picked to the command", async () => {
    await show(
      rules([
        { name: "For all", value: "global" },
        { name: "Claude", value: "claude" },
      ]),
    );
    await drawn();
    fireEvent.click(screen.getByRole("button", { name: "New rule" }));
    expect(runner).not.toHaveBeenCalled();
    fireEvent.click(within(screen.getByRole("menu")).getByText("Claude"));
    expect(runner).toHaveBeenCalledWith("agents", { command: "rule-new", choice: "claude" });
  });

  it("is not there when the plugin may not run commands", async () => {
    setOpen([{ ...PLUGIN, granted: ["ui.trees"] }]);
    await show(rules());
    await drawn();
    expect(screen.queryByRole("button", { name: "New rule" })).toBeNull();
    expect(only("r1")).toHaveLength(1);
  });

  it("tells the person when the plugin did not answer", async () => {
    runner.mockRejectedValueOnce(new Error("late"));
    const onTrouble = vi.fn();
    await show(rules());
    await drawn(PAPERS, { onTrouble });
    fireEvent.click(screen.getByRole("button", { name: "New rule" }));
    await waitFor(() => expect(onTrouble).toHaveBeenCalledWith(expect.stringContaining("Agents")));
  });
});

describe("a document dropped on a section a plugin put there", () => {
  it("goes to the folder the section is in, as if dropped on it", async () => {
    await show([
      { kind: "folder", id: "G", rows: [{ kind: "section", id: "rules", rows: [d("r1")] }] },
    ]);
    const onFile = vi.fn();
    const loose = doc("x", "loose one", "", { folder: null });
    await drawn({ ...PAPERS, docs: [...DOCS, loose] }, { onFile });
    const section = document.querySelector(
      '[data-drop-lights="section:G:plugin:rules"]',
    ) as HTMLElement;
    document.elementFromPoint = () => section;
    const from = byRow("x");
    fireEvent.pointerDown(from, { button: 0, clientX: 5, clientY: 5 });
    fireEvent.pointerMove(window, { clientX: 5, clientY: 40 });
    expect(section.className).toContain("bg-accent-soft");
    fireEvent.pointerUp(window, { clientX: 5, clientY: 40 });
    expect(onFile).toHaveBeenCalledWith("x", "G", undefined);
  });
});
