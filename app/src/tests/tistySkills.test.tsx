import en from "@locales/en/app/agents.json";
import es from "@locales/es/app/agents.json";
import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  AGENTS_CHANGED,
  AGENTS_ICON,
  AGENTS_NAME,
  holdsTistySkills,
  type TistySkills,
  tistySkills,
} from "../agentsSync";
import type { Filed, Folded } from "../core";
import { showAll } from "../hiding";
import { adopt, t } from "../locales";
import Folder from "../ui/Folder";
import { TistyOwnRow } from "../ui/TistyOwn";
import { sayings, TistySkillsPart, useTistySkills } from "../ui/TistySkills";

const agentsEn: Record<string, string> = en;
const agentsEs: Record<string, string> = es;

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  answer: (_cmd: string, _args: Record<string, unknown>): Promise<unknown> => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return ipc.answer(cmd, args ?? {});
  },
}));

const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const SKILLS = [
  {
    name: "tisty-consolidate",
    label: "tisty-consolidate",
    about: null,
    files: ["tisty-consolidate/SKILL.md"],
    yours: false,
  },
  {
    name: "tisty-daily",
    label: "tisty-daily",
    about: null,
    files: ["tisty-daily/SKILL.md"],
    yours: false,
  },
  {
    name: "tisty-handoff",
    label: "tisty-handoff",
    about: null,
    files: ["tisty-handoff/SKILL.md"],
    yours: true,
  },
  {
    name: "tisty-idea",
    label: "tisty-idea",
    about: null,
    files: ["tisty-idea/SKILL.md"],
    yours: false,
  },
  {
    name: "tisty-define",
    label: "tisty-define",
    about: null,
    files: ["tisty-define/SKILL.md"],
    yours: false,
  },
  {
    name: "tisty-task",
    label: "tisty-task",
    about: null,
    files: ["tisty-task/SKILL.md"],
    yours: false,
  },
];

const skills = (more: Partial<TistySkills> = {}): TistySkills => ({
  version: "1.50.0",
  on: false,
  leftover: [],
  skills: SKILLS,
  landing: [
    {
      assistant: "codex",
      at: "/h/.agents/skills/tisty/SKILL.md",
      standing: "write",
      readers: ["codex", "copilot", "gemini", "dsh", "cursor"],
    },
    {
      assistant: "codex",
      at: "/h/.agents/skills/tisty-handoff/SKILL.md",
      standing: "write",
      readers: ["codex", "gemini"],
    },
    {
      assistant: "codex",
      at: "/h/.agents/skills/tisty-catch-up/SKILL.md",
      standing: "write",
      readers: ["codex", "gemini"],
    },
  ],
  ...more,
});

// Like the app, every read after the switch tells what the switch left.
const STATE = {
  folder: "a",
  held: 1,
  consented: true,
  allOn: true,
  assistants: [{ id: "claude", name: "Claude", on: true }],
};

const answering = (now: TistySkills, after?: TistySkills) => {
  let held = now;
  ipc.answer = (cmd) => {
    if (cmd === "agents_state") return Promise.resolve(STATE);
    if (cmd === "agents_tisty_skills") return Promise.resolve(held);
    if (cmd === "agents_tisty_skills_take") {
      held = after ?? now;
      return Promise.resolve(held);
    }
    return Promise.resolve(null);
  };
};

const folder = (id: string, name: string, parent: string | null, holds = 0): Folded => ({
  id,
  name,
  parent,
  icon: parent ? null : AGENTS_ICON,
  color: null,
  holds,
  archived: false,
  away: false,
});

const agents = folder("a", AGENTS_NAME, null);
const global = folder("g", "Global", "a", 1);
const claude = folder("c", "Claude", "a");
const elsewhere = folder("x", "Global", null);
const folders = [agents, global, claude, elsewhere];
const docs: Filed[] = [
  { id: "d", file: "0001", title: "Tono", folder: "g", archived: false, away: false },
];

const inFolder = (at: Folded) =>
  render(<Folder folder={at} folders={folders} docs={docs} onOpen={vi.fn()} onHere={vi.fn()} />);

const ROW = /^Tisty's skills and hooks/;

function SkillsHost({ agent = "codex" }: Readonly<{ agent?: string }>) {
  const [held, setHeld] = useTistySkills();
  if (!held) return null;
  return (
    <ul>
      <TistySkillsPart agent={agent} skills={held} onTaken={setHeld} />
    </ul>
  );
}

const SEE = "Change · Tisty's skills";

const openSkills = async (see: string = SEE) => {
  await userEvent.click(await screen.findByRole("button", { name: see }));
};

const SkillsRow = () => <TistyOwnRow depth={1} step={12} />;

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
  answering(skills());
  showAll();
});

describe("Tisty's own skills", () => {
  it("only Agents' Global holds them, not a folder that happens to share the name", () => {
    expect(holdsTistySkills(global, folders)).toBe(true);
    expect(holdsTistySkills(elsewhere, folders)).toBe(false);
    expect(holdsTistySkills(claude, folders)).toBe(false);
    expect(holdsTistySkills(null, folders)).toBe(false);
  });

  it("asks once when the sidebar and the folder view ask at the same time", async () => {
    await Promise.all([tistySkills(), tistySkills()]);
    expect(sent("agents_tisty_skills")).toHaveLength(1);
    await tistySkills();
    expect(sent("agents_tisty_skills")).toHaveLength(2);
  });

  it("never hands an answer asked before a change to one asked after it", async () => {
    const before = tistySkills();
    window.dispatchEvent(new Event(AGENTS_CHANGED));
    const after = tistySkills();
    await Promise.all([before, after]);
    expect(sent("agents_tisty_skills")).toHaveLength(2);
  });

  it("before their yes says what adding them writes and reads, and needs no Agents", async () => {
    render(<SkillsHost />);
    await openSkills();
    expect(
      screen.getByText(/reads its plugin's records \(installed_plugins.json and settings.json\)/),
    ).toBeTruthy();
    expect(screen.getByText(/needs no Agents folder/)).toBeTruthy();
    expect(
      (screen.getByRole("button", { name: "Turn on here" }) as HTMLButtonElement).disabled,
    ).toBe(false);
  });

  it("sits in the agent's row as a part with no pill, and Change opens the card", async () => {
    answering(skills({ on: true, landing: [] }));
    render(<SkillsHost />);
    const see = await screen.findByRole("button", { name: SEE });
    expect(see.textContent).toBe("Change");
    expect(screen.getByText("Skills")).toBeTruthy();
    expect(screen.getByText("On for every agent")).toBeTruthy();
    expect(screen.queryByRole("switch")).toBeNull();
    expect(screen.queryByRole("dialog")).toBeNull();
    await userEvent.click(see);
    expect(screen.getByRole("dialog")).toBeTruthy();
  });

  it("offers each copy left over for removal, through the window's own command", async () => {
    const over = { assistant: "claude", at: "/h/.claude/skills/tisty/SKILL.md", changed: true };
    answering(skills({ on: true, leftover: [over] }), skills({ on: true }));
    render(<SkillsHost />);
    await openSkills();
    expect(screen.getByText(/Copies left over/)).toBeTruthy();
    expect(screen.getByText("Changed outside Tisty")).toBeTruthy();
    ipc.answer = (cmd) =>
      Promise.resolve(
        cmd === "agents_tisty_skills_leftover" ? skills({ on: true }) : skills({ on: true }),
      );
    await userEvent.click(screen.getByRole("button", { name: `Remove ${over.at}` }));
    await waitFor(() => expect(sent("agents_tisty_skills_leftover")).toHaveLength(1));
    expect(sent("agents_tisty_skills_leftover")[0].args).toEqual({ at: over.at });
    await waitFor(() => expect(screen.queryByText(/Copies left over/)).toBeNull());
  });

  it("opens the card from the sidebar with each skill, where they go and what is left out", async () => {
    render(<SkillsHost />);
    await openSkills();

    expect(
      screen.getByText(
        "Saving an idea when you ask, as one short name on Ideas that brings it back; the detail waits for its definition.",
      ),
    ).toBeTruthy();
    expect(
      screen.getByText(
        "What you did today, in a few lines by list, or as you ask, from Tisty, and from your agent's own sessions of today when you ask. It only reads, unless you ask for the diary.",
      ),
    ).toBeTruthy();
    expect(
      screen.queryByText(
        "Leaving work ready for the next session, in a task and never in a loose file.",
      ),
    ).toBeNull();
    expect(
      screen.getByText(
        "You already have a skill named tisty-handoff in Agents, so Tisty's is left out.",
      ),
    ).toBeTruthy();
    expect(screen.getByText("Where they go on this computer")).toBeTruthy();
    expect(screen.queryByText("/h/.cursor/skills")).toBeNull();
    expect(screen.getByText("/h/.agents/skills")).toBeTruthy();
    expect(screen.getByText("Codex · Copilot · Gemini · DeepSeek Harness · Cursor")).toBeTruthy();
    expect(
      screen.getByText(
        "These agents share this folder: turning them on or off here does it for all of them.",
      ),
    ).toBeTruthy();
    expect(screen.queryByText(/already has them through the Tisty plugin/)).toBeNull();
    expect(screen.getByText(/A Tisty plugin older than 1.7.0/)).toBeTruthy();
    expect(screen.getByText("From Tisty 1.50.0")).toBeTruthy();
    expect(screen.queryByText(/Turning them off takes/)).toBeNull();
  });

  it("tells what to ask the agent for each skill, in the person's language", async () => {
    render(<SkillsHost />);
    await openSkills();
    expect(screen.getByText("“Save this idea”")).toBeTruthy();
    expect(screen.getByText("“Grill me on this”")).toBeTruthy();
    expect(screen.getByText("“Let's build it”")).toBeTruthy();
    expect(screen.getByText("“What did I do today?”")).toBeTruthy();
    expect(screen.getByText("“/tisty-consolidate Budget 2027”")).toBeTruthy();
    expect(screen.queryByText("“Leave this ready for the next agent”")).toBeNull();
    expect(screen.queryByText("“Pick up where we left off”")).toBeNull();
    expect(screen.getByText("How to use them").closest("details")?.open).toBe(false);
  });

  it("tells in the folded list that an older plugin brings skills of its own", async () => {
    render(<SkillsHost />);
    await openSkills();
    const line = screen.getByText(t("tistySkillsOldPlugin"), { exact: false });
    expect(line.textContent).toContain("older than 1.7.0");
    expect(line.closest("details")).not.toBeNull();
    expect(screen.queryByText(/The Tisty plugin brings/)).toBeNull();
  });

  it("shows the label and the saying of each skill that is Tisty's", async () => {
    answering(skills({ skills: SKILLS.map((one) => ({ ...one, yours: false })) }));
    render(<SkillsHost />);
    await openSkills();
    expect(
      screen.getByText(
        "What you did today, in a few lines by list, or as you ask, from Tisty, and from your agent's own sessions of today when you ask. It only reads, unless you ask for the diary.",
      ),
    ).toBeTruthy();
    expect(screen.getByText("“What did I do today?”")).toBeTruthy();
    expect(
      screen.getByText(
        "Leaving work ready for the next session, in a task and never in a loose file.",
      ),
    ).toBeTruthy();
    expect(screen.getByText("“Leave this ready for the next agent”")).toBeTruthy();
  });

  it("says the lines in Spanish too", () => {
    adopt("es");
    expect(sayings("tisty-idea")).toEqual(["Guarda esta idea"]);
    expect(sayings("tisty-define")).toEqual(["Entrevístame sobre esto"]);
    expect(sayings("tisty-task")).toEqual(["Construyámoslo"]);
    expect(sayings("tisty-bug")).toEqual(["Registra este bug"]);
    expect(sayings("tisty-report")).toEqual(["Escribe el informe de la auditoría"]);
    expect(sayings("tisty-daily")).toEqual(["¿Qué hice hoy?"]);
    expect(sayings("tisty-consolidate")).toEqual(["/tisty-consolidate Presupuesto 2027"]);
    expect(sayings("tisty-handoff")).toEqual(["Deja esto listo para el próximo agente"]);
    expect(sayings("someone-else")).toEqual([]);
  });

  it("turns them on and closes, and then offers to turn them off", async () => {
    const on = skills({
      on: true,
      landing: [
        {
          assistant: "claude",
          at: "/h/.claude/skills/tisty/SKILL.md",
          standing: "upToDate",
          readers: ["claude"],
        },
        {
          assistant: "codex",
          at: "/h/.agents/skills/tisty/SKILL.md",
          standing: "foreign",
          readers: ["codex", "gemini"],
        },
      ],
    });
    answering(skills(), on);
    const changed = vi.fn();
    window.addEventListener(AGENTS_CHANGED, changed);
    render(<SkillsHost />);
    await openSkills();
    await userEvent.click(screen.getByRole("button", { name: "Turn on here" }));

    await waitFor(() => expect(sent("agents_tisty_skills_take")).toHaveLength(1));
    expect(sent("agents_tisty_skills_take")[0].args).toEqual({ on: true });
    await waitFor(() => expect(screen.queryByText("Where they go on this computer")).toBeNull());
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    await openSkills();
    expect(await screen.findByRole("button", { name: "Turn off on this computer" })).toBeTruthy();
    expect(screen.getByText("In sync")).toBeTruthy();
    expect(
      screen.getAllByText("A skill that is not Tisty's: left as it is").length,
    ).toBeGreaterThan(0);
    expect(screen.getByText(/Turning them off takes Tisty's untouched copies/)).toBeTruthy();
    expect(changed).toHaveBeenCalled();
    window.removeEventListener(AGENTS_CHANGED, changed);
  });

  it("says why it cannot add them when the window's command refuses", async () => {
    ipc.answer = (cmd) => {
      if (cmd === "agents_tisty_skills") return Promise.resolve(skills());
      return Promise.reject({ code: "cannotWrite", about: "disk full" });
    };
    render(<SkillsHost />);
    await openSkills();
    await userEvent.click(screen.getByRole("button", { name: "Turn on here" }));
    await waitFor(() => expect(sent("agents_tisty_skills_take")).toHaveLength(1));
    expect(await screen.findByRole("button", { name: "Turn on here" })).toBeTruthy();
  });

  it("a build without skills says so and has nothing to add", async () => {
    answering(skills({ skills: [], landing: [] }));
    const { container } = render(<SkillsRow />);
    await waitFor(() => expect(sent("agents_tisty_skills")).toHaveLength(1));
    await new Promise((done) => setTimeout(done, 20));
    expect(container.querySelector("[data-row=tisty-own]")).toBeNull();
  });

  it("asks again after each round of Agents", async () => {
    render(<SkillsRow />);
    await screen.findByRole("button", { name: ROW });
    await act(async () => {
      window.dispatchEvent(new Event(AGENTS_CHANGED));
    });
    await waitFor(() => expect(sent("agents_tisty_skills")).toHaveLength(2));
  });
});

describe("Tisty's own skills in the folder view", () => {
  it("sit in the Global section when Agents is open, and inside Global when it is", async () => {
    const view = inFolder(agents);
    expect(
      await screen.findByRole("button", { name: /^Tisty's skills and hooks: Off/ }),
    ).toBeTruthy();
    view.unmount();

    inFolder(global);
    expect(await screen.findByRole("button", { name: ROW })).toBeTruthy();
  });

  it("never sit in a folder named Global outside Agents", async () => {
    const { container } = inFolder(elsewhere);
    expect(container.querySelector("[data-row=tisty-own]")).toBeNull();
    expect(sent("agents_tisty_skills")).toHaveLength(0);
  });

  it("an empty Global does not say it holds nothing above Tisty's skills", async () => {
    render(
      <Folder
        folder={{ ...global, holds: 0 }}
        folders={folders}
        docs={[]}
        onOpen={vi.fn()}
        onHere={vi.fn()}
      />,
    );
    expect(await screen.findByRole("button", { name: ROW })).toBeTruthy();
    expect(screen.queryByText("nothing in here yet")).toBeNull();
  });

  it("an empty Global in the Agents view is not called empty beside Tisty's skills", async () => {
    render(
      <Folder
        folder={agents}
        folders={[agents, { ...global, holds: 0 }]}
        docs={[]}
        onOpen={vi.fn()}
        onHere={vi.fn()}
      />,
    );
    expect(await screen.findByRole("button", { name: ROW })).toBeTruthy();
    expect(screen.queryByText("empty")).toBeNull();
  });
});

describe("Tisty's own skills are turned off, never deleted", () => {
  it("the card turns them on and off, and nowhere does it offer to delete them", async () => {
    const { container } = render(<SkillsHost />);
    const row = await screen.findByRole("button", { name: SEE });
    fireEvent.contextMenu(row);
    fireEvent.keyDown(row, { key: "F10", shiftKey: true });
    fireEvent.keyDown(row, { key: "Delete" });
    expect(screen.queryByRole("menu")).toBeNull();
    await userEvent.click(row);
    expect(screen.getByRole("button", { name: "Turn on here" })).toBeTruthy();
    const said = (document.body.textContent ?? "") + (container.textContent ?? "");
    expect(said).not.toMatch(/Delete|Eliminar/);
    expect(sent("agents_tisty_skills_take")).toHaveLength(0);
  });

  it("says in its row that they are off, and a click opens the card without turning anything", async () => {
    render(<SkillsHost />);
    await openSkills();
    expect(screen.getByRole("button", { name: "Turn on here" })).toBeTruthy();
    expect(sent("agents_tisty_skills_take")).toHaveLength(0);
  });

  it("says in Spanish that they are off, and turning them off is not deleting", async () => {
    adopt("es");
    answering(skills({ on: true }));
    render(<SkillsHost />);
    await openSkills("Cambiar · Skills de Tisty");
    expect(screen.getByRole("button", { name: "Apagar en este equipo" })).toBeTruthy();
    expect(
      screen.getByText(/Apagarlas saca de las carpetas de tus agentes las copias intactas/),
    ).toBeTruthy();
    expect(screen.getByText(/listas para encenderlas otra vez/)).toBeTruthy();
  });
});

describe("every state a copy of Tisty's skill can be in", () => {
  it("has its words in English and Spanish, never the code's own name", () => {
    const standings = [
      "noConsent",
      "held",
      "unproven",
      "empty",
      "linked",
      "broken",
      "upToDate",
      "agreed",
      "write",
      "wrote",
      "outside",
      "both",
      "foreign",
      "unreadable",
    ];
    for (const side of [agentsEn, agentsEs]) {
      for (const one of standings) {
        expect(side).toHaveProperty(`tistyLanding_${one}`);
      }
    }
  });
});

describe("a copy left over that Tisty may not open", () => {
  it("says nothing of whether it changed", async () => {
    const over = { assistant: "claude", at: "/h/.claude/skills/tisty/SKILL.md", changed: null };
    answering(skills({ leftover: [over] }));
    render(<SkillsHost />);
    await openSkills();
    expect(screen.getByText(over.at)).toBeTruthy();
    expect(screen.queryByText("Changed outside Tisty")).toBeNull();
  });
});

describe("the sidebar row of Tisty's skills and hooks says its standing in words", () => {
  it.each([
    ["en", false, "Tisty's skills and hooks: Off", "off"],
    ["en", true, "Tisty's skills and hooks: On", "on"],
    ["es", false, "Skills y hooks de Tisty: Apagados", "off"],
    ["es", true, "Skills y hooks de Tisty: Encendidos", "on"],
  ] as const)(
    "in %s, on=%s: name and title carry the state and the dot shows it",
    async (lang, on, words, dot) => {
      adopt(lang);
      answering(skills({ on }));
      render(<SkillsRow />);
      const button = await screen.findByRole("button", { name: words });
      expect(button.getAttribute("title")).toBe(words);
      expect(button.getAttribute("data-dot")).toBe(dot);
      expect(button.textContent).toBe(lang === "en" ? "Skills and hooks" : "Skills y hooks");
      expect(button.querySelector(`[data-dot=${dot}]`)).not.toBeNull();
    },
  );
});

const landed = (assistant: string, at: string, readers: string[], standing = "upToDate") => ({
  assistant,
  at,
  standing,
  readers,
});

const SHARED_LINE =
  "These agents share this folder: turning them on or off here does it for all of them.";

describe("the card names a folder by the agents that read it", () => {
  it("names a shared folder by the readers found and says it is shared", async () => {
    answering(
      skills({
        landing: [landed("codex", "/h/.agents/skills/tisty/SKILL.md", ["codex", "opencode"])],
      }),
    );
    render(<SkillsHost />);
    await openSkills();

    expect(screen.getByText("Codex · OpenCode")).toBeTruthy();
    expect(screen.getByText("/h/.agents/skills")).toBeTruthy();
    expect(screen.getByText(SHARED_LINE)).toBeTruthy();
  });

  it("names Devin Desktop when it is one of the readers", async () => {
    answering(
      skills({
        landing: [landed("codex", "/h/.agents/skills/tisty/SKILL.md", ["codex", "devin"])],
      }),
    );
    render(<SkillsHost />);
    await openSkills();

    expect(screen.getByText("Codex · Devin Desktop")).toBeTruthy();
  });

  it("names a folder of one reader by that reader alone and never says it is shared", async () => {
    answering(
      skills({
        landing: [landed("kiro", "/h/.kiro/skills/tisty/SKILL.md", ["kiro"])],
      }),
    );
    render(<SkillsHost />);
    await openSkills();

    expect(screen.getByText("Kiro")).toBeTruthy();
    expect(screen.getByText("/h/.kiro/skills")).toBeTruthy();
    expect(screen.queryByText(SHARED_LINE)).toBeNull();
    expect(screen.queryByText(/Codex/)).toBeNull();
  });

  it("lists the shared folder and each dedicated one apart, the shared one last", async () => {
    answering(
      skills({
        landing: [
          landed("codex", "/h/.agents/skills/tisty/SKILL.md", ["codex", "roo", "opencode"]),
          landed("cline", "/h/.cline/skills/tisty/SKILL.md", ["cline"]),
          landed("antigravity", "/h/.gemini/config/skills/tisty/SKILL.md", ["antigravity"]),
        ],
      }),
    );
    render(<SkillsHost />);
    await openSkills();

    expect(screen.getByText("Codex · Roo Code · OpenCode")).toBeTruthy();
    expect(screen.getByText("Cline")).toBeTruthy();
    expect(screen.getByText("Antigravity")).toBeTruthy();
    expect(screen.getAllByText(SHARED_LINE)).toHaveLength(1);
  });
});

describe("an agent's row counts the folder it reads as its own", () => {
  const line = (agent: string, name: string, now: TistySkills) =>
    render(
      <ul aria-label={name}>
        <TistySkillsPart agent={agent} skills={now} onTaken={() => {}} />
      </ul>,
    );

  const shared = landed(
    "codex",
    "/h/.agents/skills/tisty/SKILL.md",
    ["codex", "opencode"],
    "write",
  );

  it("an OpenCode row counts the shared landing as its own and says it is behind", () => {
    line("opencode", "OpenCode", skills({ on: true, landing: [shared] }));

    expect(screen.getByText("To bring up to date")).toBeTruthy();
    expect(screen.queryByText("Not here")).toBeNull();
  });

  it("an OpenCode row with the shared landing up to date says nothing is amiss", () => {
    const now = skills({
      on: true,
      skills: [],
      landing: [{ ...shared, standing: "upToDate" }],
    });
    line("opencode", "OpenCode", now);

    expect(screen.queryByText("Not here")).toBeNull();
    expect(screen.queryByText("To bring up to date")).toBeNull();
    expect(screen.queryByText("Not all up to date")).toBeNull();
  });

  it("an agent that the folder is not read by is told it is not there", () => {
    line("roo", "Roo Code", skills({ on: true, landing: [shared] }));

    expect(screen.getByText("Not here")).toBeTruthy();
  });

  it("a dedicated folder is its agent's alone", () => {
    const own = landed("kiro", "/h/.kiro/skills/tisty/SKILL.md", ["kiro"], "write");
    const now = skills({ on: true, landing: [own] });
    const { unmount } = line("kiro", "Kiro", now);
    expect(screen.getByText("To bring up to date")).toBeTruthy();
    unmount();

    line("opencode", "OpenCode", now);
    expect(screen.getByText("Not here")).toBeTruthy();
  });

  it("an agent that is not on the landing but names the folder's owner is still its own", () => {
    const owner = landed("opencode", "/h/.agents/skills/tisty/SKILL.md", [], "write");
    line("opencode", "OpenCode", skills({ on: true, landing: [owner] }));

    expect(screen.getByText("To bring up to date")).toBeTruthy();
  });

  it("with the switch off the row says nothing of the folder", () => {
    line("opencode", "OpenCode", skills({ on: false, landing: [shared] }));

    expect(screen.queryByText("To bring up to date")).toBeNull();
    expect(screen.queryByText("Not here")).toBeNull();
  });
});

describe("the skills part of an agent's row", () => {
  const line = (agent: string, now: TistySkills) =>
    render(
      <ul>
        <TistySkillsPart agent={agent} skills={now} onTaken={() => {}} />
      </ul>,
    );

  const readers = (names: string[]) =>
    landed("claude", "/h/.agents/skills/tisty/SKILL.md", ["claude", ...names], "upToDate");

  it("says on for every agent, or off for every agent", () => {
    const { unmount } = line("claude", skills({ on: true, landing: [] }));
    expect(screen.getByText("On for every agent")).toBeTruthy();
    unmount();
    line("claude", skills({ on: false, landing: [] }));
    expect(screen.getByText("Off for every agent")).toBeTruthy();
  });

  it("does not say the plugin brings them, and says they are off", () => {
    line("claude", skills({ on: false, landing: [readers(["codex"])] }));
    expect(screen.queryByText("The Tisty plugin brings them")).toBeNull();
    expect(screen.getByText("Off for every agent")).toBeTruthy();
  });

  it("says who else reads the folder, up to three names", () => {
    line("claude", skills({ on: true, landing: [readers(["codex", "cursor", "gemini"])] }));
    expect(screen.getByText("Also read by Codex, Cursor, Gemini")).toBeTruthy();
  });

  it("says and N more when more than three read it", () => {
    line(
      "claude",
      skills({
        on: true,
        landing: [readers(["codex", "cursor", "gemini", "kiro", "roo"])],
      }),
    );
    expect(screen.getByText("Also read by Codex, Cursor, Gemini and 2 more")).toBeTruthy();
  });

  it("says and 1 more with exactly four others, and leaves the agent itself out", () => {
    line(
      "claude",
      skills({
        on: true,
        landing: [readers(["codex", "cursor", "gemini", "kiro"])],
      }),
    );
    expect(screen.getByText("Also read by Codex, Cursor, Gemini and 1 more")).toBeTruthy();
    expect(screen.queryByText(/Claude Code/)).toBeNull();
  });

  it("counts each reader once across the folders", () => {
    const other = landed(
      "claude",
      "/h/.claude/skills/tisty/SKILL.md",
      ["claude", "codex"],
      "upToDate",
    );
    line("claude", skills({ on: true, landing: [readers(["codex"]), other] }));
    expect(screen.getByText("Also read by Codex")).toBeTruthy();
  });

  it("says nothing of other readers when the folder is its own", () => {
    line("claude", skills({ on: true, landing: [readers([])] }));
    expect(screen.queryByText(/Also read by/)).toBeNull();
  });

  it("says it in Spanish", () => {
    adopt("es");
    line(
      "claude",
      skills({
        on: true,
        landing: [readers(["codex", "cursor", "gemini", "kiro", "roo"])],
      }),
    );
    expect(screen.getByText("También la leen Codex, Cursor, Gemini y 2 más")).toBeTruthy();
    expect(screen.getByText("Encendidas para todos los agentes")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Cambiar · Skills de Tisty" })).toBeTruthy();
  });
});

describe("the words of Tisty's own skills", () => {
  it("give every skill with a label at least its first saying, in both languages", () => {
    const names = Object.keys(agentsEn)
      .filter((key) => key.startsWith("tistySkill_"))
      .map((key) => key.slice("tistySkill_".length));
    expect(names).toEqual([
      "tisty-idea",
      "tisty-define",
      "tisty-task",
      "tisty-bug",
      "tisty-report",
      "tisty-daily",
      "tisty-handoff",
      "tisty-consolidate",
    ]);
    for (const name of names) {
      for (const words of [agentsEn, agentsEs] as Record<string, string>[]) {
        expect(words[`tistySkillSay_${name}_1`], name).toBeTruthy();
      }
    }
  });
});
