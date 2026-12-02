import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { AGENTS_ICON, AGENTS_NAME } from "../agentsSync";
import type { Filed, Folded, Papers, Wired } from "../core";
import { showAll } from "../hiding";
import { adopt } from "../locales";
import Tree from "../ui/Tree";

const ipc = vi.hoisted(() => ({
  rows: [] as unknown[],
  skillsOn: true,
  hookLook: null as unknown,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    if (cmd === "places_rules") {
      const open = { makes: ["doc"], pages: true, moves: true, copies: true };
      const shut = { makes: [], pages: false, moves: false, copies: false };
      return Promise.resolve({ plain: open, agents: open, ideas: shut, diary: shut });
    }
    if (cmd === "agents_rows") return Promise.resolve(ipc.rows);
    if (cmd === "agent_hook_look") return Promise.resolve(ipc.hookLook);
    if (cmd === "agents_state") {
      return Promise.resolve({
        folder: "A",
        held: 1,
        consented: true,
        allOn: true,
        assistants: [],
      });
    }
    if (cmd === "agents_tisty_skills") {
      return Promise.resolve({
        version: "1.50.0",
        on: ipc.skillsOn,
        leftover: [],
        skills: [
          { name: "tisty", label: "tisty", about: null, files: ["tisty/SKILL.md"], yours: false },
        ],
        landing: [],
      });
    }
    return Promise.resolve([]);
  },
}));

const folder = (
  id: string,
  name: string,
  parent: string | null,
  more: Partial<Folded> = {},
): Folded => ({
  id,
  name,
  parent,
  icon: null,
  color: null,
  holds: 0,
  archived: false,
  away: false,
  ...more,
});

const doc = (id: string, title: string, at: string): Filed => ({
  id,
  file: `f-${id}`,
  title,
  folder: at,
  archived: false,
  away: false,
});

const FOLDERS = [
  folder("A", AGENTS_NAME, null, { icon: AGENTS_ICON }),
  folder("G", "Global", "A"),
  folder("C", "Claude", "A", { holds: 1 }),
  folder("M", "desk", "A", { agents: { computer: "Desk", mine: true, room: false } }),
  folder("MC", "Claude", "M", { agents: { mine: true, room: true } }),
];
const RULE = doc("r1", "Horario", "C");
const PAPERS: Papers = { folders: FOLDERS, docs: [RULE] };

const ruleRow = {
  file: RULE.file,
  everyone: true,
  kind: "rule",
  level: "claude",
  name: "rules/horario.md",
  label: "Horario",
  skill: null,
};

const hooked = (more: Partial<Wired> = {}): Wired => ({
  id: "claude",
  name: "Claude",
  at: "/h/claude",
  wired: true,
  astray: false,
  maybe: false,
  byHand: false,
  manual: { file: "c.json", snippet: "{}" },
  hooks: { on: true, at: "/h/claude/hooks.json" },
  ...more,
});

beforeEach(() => {
  adopt("es");
  showAll();
  document.elementFromPoint = () => null;
  ipc.rows = [ruleRow];
  ipc.skillsOn = true;
  ipc.hookLook = null;
});

const drawn = async (props: Partial<Parameters<typeof Tree>[0]> = {}) => {
  const view = render(<Tree papers={PAPERS} onOpen={vi.fn()} onFile={vi.fn()} {...props} />);
  for (let round = 0; round < 8; round += 1) {
    await waitFor(() => expect(screen.queryAllByRole("button").length).toBeGreaterThan(0));
    const shut = screen.queryAllByRole("button", {
      name: /^(Desplegar|Abrir|Open|Unfold|Expand) /,
    });
    if (shut.length === 0) break;
    for (const one of shut) fireEvent.click(one);
  }
  return view;
};

const asked = "Nueva regla, para todos tus equipos";

describe("the groups of Global in the tree", () => {
  it("draws a rule for all under Global > Reglas > Claude, once, and not the folder it is kept in", async () => {
    const { container } = await drawn();
    await waitFor(() => expect(screen.getByText("Horario")).toBeTruthy());
    expect(screen.getAllByText("Horario")).toHaveLength(1);
    expect(screen.getByText("Reglas")).toBeTruthy();
    // The sub-heading of Global and the Claude folder inside this computer's; the root one is not drawn.
    expect(screen.getAllByText("Claude")).toHaveLength(2);
    const global = screen.getByText("Todos tus equipos");
    const heading = screen.getByText("Reglas");
    const rule = screen.getByText("Horario");
    const follows = (a: Node, b: Node) =>
      Boolean(a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING);
    expect(follows(global, heading)).toBe(true);
    expect(follows(heading, rule)).toBe(true);
    expect(container.querySelector('[data-row="C"]')).toBeNull();
  });

  it("makes no heading a row nor a drop target, and the projected rule no drop target", async () => {
    const { container } = await drawn();
    await waitFor(() => expect(screen.getByText("Horario")).toBeTruthy());
    for (const word of ["Reglas", "De Tisty"]) {
      const heading = screen.getByText(word);
      expect(heading.closest("[data-row]")?.getAttribute("data-row")).toMatch(/^section:G:/);
      expect(heading.closest("[data-drop]")).toBeNull();
    }
    expect(container.querySelector('[data-drop="r1"]')).toBeNull();
    expect(container.querySelector('[data-row="r1"]')).not.toBeNull();
  });

  it("calls onNewRule with the agent from the plus button, a row and not a folder", async () => {
    const onNewRule = vi.fn();
    const { container } = await drawn({ onNewRule });
    const plus = await screen.findByRole("button", { name: asked });
    expect(plus.getAttribute("data-row")).toBe("rules:new");
    expect(plus.closest("[data-drop]")).toBeNull();
    expect(container.querySelector('[data-drop="rules:new"]')).toBeNull();
    fireEvent.click(plus);
    expect(onNewRule).not.toHaveBeenCalled();
    fireEvent.click(await screen.findByRole("menuitem", { name: "Claude" }));
    expect(onNewRule).toHaveBeenCalledWith("claude");
    expect(onNewRule).toHaveBeenCalledTimes(1);
  });

  it("reaches the plus button with ArrowDown from the row above", async () => {
    const { container } = await drawn({ onNewRule: vi.fn() });
    const plus = await screen.findByRole("button", { name: asked });
    const global = container.querySelector<HTMLElement>('[data-row="G"]') as HTMLElement;
    const heading = container.querySelector<HTMLElement>(
      '[data-row="section:G:rules"]',
    ) as HTMLElement;
    global.focus();
    fireEvent.keyDown(global, { key: "ArrowDown" });
    expect(document.activeElement).toBe(heading);
    fireEvent.keyDown(heading, { key: "ArrowDown" });
    expect(document.activeElement).toBe(plus);
    fireEvent.keyDown(plus, { key: "ArrowUp" });
    expect(document.activeElement).toBe(heading);
    fireEvent.keyDown(heading, { key: "ArrowUp" });
    expect(document.activeElement).toBe(global);
  });

  it("goes to the first and the last row with Home and End from the plus button", async () => {
    const { container } = await drawn({ onNewRule: vi.fn() });
    const plus = await screen.findByRole("button", { name: asked });
    const all = [...container.querySelectorAll<HTMLElement>("[data-row]")];
    plus.focus();

    fireEvent.keyDown(plus, { key: "End" });
    expect(document.activeElement).toBe(all[all.length - 1]);

    fireEvent.keyDown(document.activeElement as HTMLElement, { key: "Home" });
    expect(document.activeElement).toBe(all[0]);
  });

  it("speaks English too", async () => {
    adopt("en");
    await drawn({ onNewRule: vi.fn() });
    await screen.findByRole("button", { name: "New rule, for all your computers" });
    expect(screen.getByText("Rules")).toBeTruthy();
  });

  it("draws one Tisty row under From Tisty even with hooks, and it opens the hooks from its card", async () => {
    ipc.skillsOn = false;
    const onHooks = vi.fn();
    const { container, rerender } = await drawn({ agents: [hooked({ hooks: null })], onHooks });
    await screen.findByText("Horario");
    expect(container.querySelector("[data-row=tisty-own]")).toBeNull();
    rerender(
      <Tree
        papers={PAPERS}
        onOpen={vi.fn()}
        onFile={vi.fn()}
        agents={[hooked()]}
        onHooks={onHooks}
      />,
    );
    const line = await screen.findByRole("button", {
      name: "Skills y hooks de Tisty: Encendidos",
    });
    expect(line.getAttribute("data-row")).toBe("tisty-own");
    expect(line.getAttribute("data-dot")).toBe("on");
    expect(container.querySelectorAll("[data-row=tisty-own]")).toHaveLength(1);
    fireEvent.click(line);
    fireEvent.click(await screen.findByRole("button", { name: "Ver en Agentes" }));
    expect(onHooks).toHaveBeenCalledTimes(1);
  });

  it("keeps Hooks for the person's own hooks: no heading without a plus or a hook", async () => {
    await drawn({ agents: [hooked()], onHooks: vi.fn() });
    await screen.findByRole("button", { name: /^Skills y hooks de Tisty/ });
    expect(screen.queryByText("Hooks")).toBeNull();
  });

  it("draws a person's hook with its dot on its own row, and no Register or Verify", async () => {
    const hook = doc("h1", "guard.sh", "G");
    ipc.rows = [
      ruleRow,
      {
        file: hook.file,
        everyone: true,
        kind: "hook",
        level: "global",
        name: "guard.sh",
        label: "guard.sh",
        skill: null,
      },
    ];
    ipc.hookLook = {
      file: hook.file,
      name: "guard.sh",
      script: "exit 0\n",
      event: "before-tool",
      tools: "any",
      timeout: 10,
      agents: ["claude-code"],
      print: "p",
      state: "registered",
      door: true,
      kept: true,
      here: [],
      distros: [],
    };
    const { container } = await drawn({ papers: { folders: FOLDERS, docs: [RULE, hook] } });
    const dot = await screen.findByRole("img", { name: "Registrado donde corre" });
    expect(dot.parentElement?.querySelector('[data-row="h1"]')).not.toBeNull();
    expect(container.querySelectorAll('[data-row="h1"]')).toHaveLength(1);
    expect(screen.queryByRole("button", { name: "Registrar" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Verificar" })).toBeNull();
  });

  it("puts the Tisty skills row under From Tisty, with no Skills heading of its own", async () => {
    await drawn();
    const from = await screen.findByText("De Tisty");
    const row = await screen.findByText("Skills y hooks");
    expect(from.compareDocumentPosition(row) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(from.closest("[data-row]")?.getAttribute("data-row")).toBe("section:G:tisty");
    expect(screen.queryByText("Skills")).toBeNull();
    expect(row.closest("button")?.getAttribute("data-dot")).toBe("on");
  });

  it("walks the plus of Rules, the rule, the plus of Hooks and the Tisty row with the arrow keys, in order", async () => {
    const { container } = await drawn({
      onNewRule: vi.fn(),
      onNewHook: vi.fn(),
      agents: [hooked()],
      onHooks: vi.fn(),
    });
    const keys = [
      "section:G:rules",
      "rules:new",
      "r1",
      "section:G:hooks",
      "hooks:new",
      "section:G:tisty",
      "tisty-own",
    ];
    const rowOf = (key: string) =>
      container.querySelector<HTMLElement>(`[data-row="${key}"]`) as HTMLElement;
    for (const key of keys) await waitFor(() => expect(rowOf(key)).not.toBeNull());
    const inDom = [...container.querySelectorAll<HTMLElement>("[data-row]")]
      .map((one) => one.getAttribute("data-row") ?? "")
      .filter((one) => keys.includes(one));
    expect(inDom).toEqual(keys);
    expect(["-1", "0"]).toContain(rowOf("tisty-own").getAttribute("tabindex"));
    rowOf(keys[0]).focus();
    for (let at = 1; at < keys.length; at += 1) {
      fireEvent.keyDown(document.activeElement as HTMLElement, { key: "ArrowDown" });
      expect(document.activeElement).toBe(rowOf(keys[at]));
    }
    for (let at = keys.length - 2; at >= 0; at -= 1) {
      fireEvent.keyDown(document.activeElement as HTMLElement, { key: "ArrowUp" });
      expect(document.activeElement).toBe(rowOf(keys[at]));
    }
  });
});
