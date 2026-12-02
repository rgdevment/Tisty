import { fireEvent, render, screen, within } from "@testing-library/react";
import { type ReactNode, useState } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { AgentGroups } from "../agentGroups";
import type { AgentRow } from "../agentsSync";
import type { Filed, Folded, Wired } from "../core";
import { adopt } from "../locales";
import AgentGroupRows from "../ui/AgentGroupRows";
import HomeSkills from "../ui/HomeSkills";
import type { Sections } from "../ui/TreeSection";

const ipc = vi.hoisted(() => ({ look: null as unknown }));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    if (cmd === "agents_tisty_skills") {
      return Promise.resolve({
        version: "1.50.0",
        on: true,
        leftover: [],
        skills: [
          { name: "tisty", label: "tisty", about: null, files: ["tisty/SKILL.md"], yours: false },
        ],
        landing: [],
        plugged: [],
      });
    }
    if (cmd === "agent_hook_look") return Promise.resolve(ipc.look);
    if (cmd === "agents_skill_readers" || cmd === "agents_skills_short") return Promise.resolve([]);
    return Promise.resolve(null);
  },
}));

const STEP = 12;

const doc = (file: string): Filed => ({
  id: `id-${file}`,
  file,
  title: file,
  folder: "global",
  archived: false,
  away: false,
  wrote: "2026-11-19T10:00:00Z",
});

const claude: Wired = {
  id: "claude",
  name: "Claude",
  at: "/home/claude",
  wired: true,
  astray: false,
  maybe: false,
  byHand: false,
  manual: { file: "claude.json", snippet: "{}" },
  hooks: { on: true, at: "/home/claude/hooks.json" },
};

const FULL: AgentGroups = {
  rules: [{ level: "claude", named: "Claude", docs: [doc("rule-a")] }],
  ruleTargets: [{ level: "claude", named: "Claude" }],
  skills: [{ doc: doc("skill-a") }],
  hooks: [doc("hook-a")],
  left: [],
  emptied: new Set(),
};

const useHeld = () => {
  const [shut, setShut] = useState<Set<string>>(new Set());
  const sections: Sections = {
    shut: (key) => shut.has(key),
    turn: (key) =>
      setShut((were) => {
        const next = new Set(were);
        if (!next.delete(key)) next.add(key);
        return next;
      }),
  };
  return { sections, shut };
};

const rowed = (one: Filed, depth: number, trail?: ReactNode) => (
  <li key={one.id} style={{ paddingLeft: `${8 + depth * STEP}px` }}>
    {one.title}
    {trail}
  </li>
);

const pad = (el: HTMLElement) => parseInt(el.style.paddingLeft, 10);

function Groups({ scope = "here", depth = 0 }: Readonly<{ scope?: string; depth?: number }>) {
  const { sections, shut } = useHeld();
  return (
    <>
      <output data-testid="shut">{[...shut].sort().join(",")}</output>
      <ul>
        <AgentGroupRows
          groups={FULL}
          scope={scope}
          sections={sections}
          depth={depth}
          step={STEP}
          paper={rowed}
          skill={() => null}
          rowOf={(key) => ({ "data-row": key }) as never}
          tistySkills
          agents={[claude]}
          onHooks={vi.fn()}
          onNewHook={vi.fn()}
          onNewRule={vi.fn()}
          onNewSkill={vi.fn()}
        />
      </ul>
    </>
  );
}

const section = (name: RegExp) => screen.getByRole("button", { name });

beforeEach(() => {
  adopt("en");
  ipc.look = null;
});

describe("the sections of AgentGroupRows", () => {
  it("draws Skills, Rules, Hooks and From Tisty as sections that arrive open", async () => {
    render(<Groups />);
    await screen.findByText("Skills and hooks");
    for (const key of ["skills", "rules", "hooks", "tisty"]) {
      const button = document.querySelector(`[data-row="section:here:${key}"]`);
      expect(button?.getAttribute("aria-expanded")).toBe("true");
    }
  });

  it("collapses each section on its own and leaves the others standing", async () => {
    render(<Groups />);
    await screen.findByText("Skills and hooks");

    fireEvent.click(section(/^Close Skills$/));
    expect(screen.queryByText("skill-a")).toBeNull();
    expect(screen.getByText("rule-a")).toBeTruthy();
    expect(screen.getByText("hook-a")).toBeTruthy();
    expect(screen.getByText("Skills and hooks")).toBeTruthy();

    fireEvent.click(section(/^Close Rules$/));
    expect(screen.queryByText("rule-a")).toBeNull();
    expect(screen.getByText("hook-a")).toBeTruthy();

    fireEvent.click(section(/^Close Hooks$/));
    expect(screen.queryByText("hook-a")).toBeNull();
    expect(screen.queryByRole("button", { name: "Register" })).toBeNull();
    expect(screen.getByText("Skills and hooks")).toBeTruthy();

    fireEvent.click(section(/^Close From Tisty$/));
    expect(screen.queryByText("Skills and hooks")).toBeNull();

    fireEvent.click(section(/^Open Rules$/));
    expect(screen.getByText("rule-a")).toBeTruthy();
    expect(screen.queryByText("skill-a")).toBeNull();
  });

  it("keys each section by its scope, so another folder keeps its own state", async () => {
    render(<Groups scope="desk" />);
    await screen.findByText("Skills and hooks");
    fireEvent.click(section(/^Close Rules$/));
    fireEvent.click(section(/^Close Hooks$/));
    expect(screen.getByTestId("shut").textContent).toBe("section:desk:hooks,section:desk:rules");
  });

  it("draws the rows one step deeper than their heading, and a rule's document one more", async () => {
    render(<Groups depth={1} />);
    await screen.findByText("Skills and hooks");
    const skills = pad(section(/^Close Skills$/));

    expect(skills).toBe(8 + STEP + 4);
    expect(pad(screen.getByText("skill-a"))).toBe(8 + 2 * STEP);
    expect(pad(screen.getByText("skill-a")) - skills).toBe(STEP - 4);
    expect(pad(screen.getByText("hook-a"))).toBe(8 + 2 * STEP);
    expect(pad(screen.getByText("rule-a"))).toBe(8 + 3 * STEP);
  });

  it("puts a hook's dot on the hook's own row, with no Register or Verify in the sidebar", async () => {
    ipc.look = {
      file: "hook-a",
      name: "hook-a.sh",
      script: "echo\n",
      event: "before-tool",
      tools: "shell",
      timeout: 10,
      agents: ["claude-code"],
      print: "p",
      state: "waiting",
      door: true,
      kept: false,
      here: [],
      distros: [],
    };
    render(<Groups depth={0} />);
    const dot = await screen.findByRole("img", { name: "Waits to be registered" });
    expect(dot.closest("li")?.textContent).toBe("hook-a");
    expect(pad(dot.closest("li") as HTMLElement)).toBe(8 + STEP);
    expect(screen.queryByRole("button", { name: "Register" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Verify" })).toBeNull();
  });
});

const home = (id: string): Folded => ({
  id,
  name: "desk",
  parent: null,
  icon: null,
  color: null,
  holds: 0,
  archived: false,
  away: false,
});

function Home({
  folders = true,
  skilled = false,
  onNewSkill,
}: Readonly<{ folders?: boolean; skilled?: boolean; onNewSkill?: () => void }>) {
  const { sections } = useHeld();
  const skill: Filed = { ...doc("skill-b"), folder: "H" };
  const extra: Filed = { ...doc("skill-c"), folder: "H" };
  const docs = skilled ? [skill, extra] : [skill];
  const rowFor = (one: Filed, name: string): [string, AgentRow] => [
    one.file,
    {
      file: one.file,
      everyone: false,
      kind: "skill",
      level: "claude",
      name,
      label: "x",
      skill: skilled ? "x" : null,
    },
  ];
  const rows = new Map<string, AgentRow>([
    rowFor(skill, "x/SKILL.md"),
    ...(skilled ? [rowFor(extra, "x/notes.md")] : []),
  ]);
  return (
    <ul>
      <HomeSkills
        top="H"
        depth={1}
        step={STEP}
        papers={{ folders: [home("H")], docs }}
        rows={rows}
        folders={folders}
        rest={<li>inside-rest</li>}
        rowOf={(key) => ({ "data-row": key }) as never}
        paper={rowed}
        skill={(one, depth) => (
          <li key={one.key} style={{ paddingLeft: `${8 + depth * STEP}px` }}>
            skill-group
          </li>
        )}
        onNewSkill={onNewSkill}
        sections={sections}
      />
    </ul>
  );
}

describe("HomeSkills", () => {
  it("wraps what Tree hands it in Rules and memory, and collapses it", () => {
    render(<Home />);
    const button = section(/^Close Rules and memory$/);
    expect(button.getAttribute("data-row")).toBe("section:H:rules-memory");
    const holds = document.getElementById("holds-section:H:rules-memory") as HTMLElement;
    expect(within(holds).getByText("inside-rest")).toBeTruthy();
    fireEvent.click(button);
    expect(screen.queryByText("inside-rest")).toBeNull();
    fireEvent.click(section(/^Open Rules and memory$/));
    expect(screen.getByText("inside-rest")).toBeTruthy();
  });

  it("collapses Skills apart from Rules and memory, with its rows one step deeper", () => {
    render(<Home onNewSkill={vi.fn()} />);
    const skills = section(/^Close Skills$/);
    expect(skills.getAttribute("data-row")).toBe("section:H:skills");
    expect(pad(skills)).toBe(8 + STEP + 4);
    expect(pad(screen.getByText("skill-b"))).toBe(8 + 2 * STEP);
    fireEvent.click(skills);
    expect(screen.queryByText("skill-b")).toBeNull();
    expect(screen.getByText("inside-rest")).toBeTruthy();
  });

  it("draws a skill with several files as a group, one step deeper than the heading", () => {
    render(<Home skilled />);
    expect(pad(screen.getByText("skill-group"))).toBe(8 + 2 * STEP);
    expect(screen.queryByText("skill-b")).toBeNull();
  });

  it("draws the rest bare, with no Rules and memory section, when there are no folders", () => {
    render(<Home folders={false} />);
    expect(screen.getByText("inside-rest")).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Rules and memory/ })).toBeNull();
  });

  it("draws no Skills section when it holds none and cannot make one", () => {
    render(
      <ul>
        <HomeSkills
          top="H"
          depth={1}
          step={STEP}
          papers={{ folders: [home("H")], docs: [] }}
          rows={new Map()}
          folders={false}
          rest={<li>inside-rest</li>}
          rowOf={() => ({})}
          paper={rowed}
          skill={() => null}
          sections={{ shut: () => false, turn: () => {} }}
        />
      </ul>,
    );
    expect(screen.queryByRole("button", { name: /Skills/ })).toBeNull();
  });
});
