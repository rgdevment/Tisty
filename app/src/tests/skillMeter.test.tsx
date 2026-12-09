import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AgentDoc } from "../agentDocs";
import { neverChosen, skillChecks } from "../agentFronts";
import type { AgentRow, AgentsState } from "../agentsSync";
import type { Filed } from "../core";
import { lookSkillUse, useSkillUse } from "../hookMeter";
import { adopt } from "../locales";
import {
  costSaid,
  lookSkillMeters,
  measureSkills,
  meterFor,
  type SkillMeter,
  skillKey,
  unseenSaid,
  unused,
  usesSaid,
} from "../skillMeter";
import AgentsSettings from "../ui/AgentsSettings";
import HomeSkills from "../ui/HomeSkills";
import SkillUse, { SkillChecks } from "../ui/SkillUse";
import { LiveRows } from "./rowsShell";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: unknown }[],
  on: true,
  meters: [] as unknown,
  state: null as unknown,
  hold: null as null | ((seen: boolean) => Promise<boolean>),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: unknown) => {
    ipc.calls.push({ cmd, args });
    if (cmd === "agent_skill_use_set") ipc.on = (args as { on: boolean }).on;
    if (cmd === "agent_skill_use") return ipc.hold ? ipc.hold(ipc.on) : Promise.resolve(ipc.on);
    if (cmd === "agent_skill_meters") return Promise.resolve(ipc.meters);
    if (cmd === "agents_state") return Promise.resolve(ipc.state);
    if (cmd === "agents_look") return Promise.resolve(null);
    return Promise.resolve(null);
  },
}));

const meter = (more: Partial<SkillMeter> = {}): SkillMeter => ({
  skill: "deploy",
  uses: 0,
  byAgent: 0,
  byPerson: 0,
  last: null,
  usedDays: 0,
  unseenIn: [],
  alwaysTokens: 120,
  onUseTokens: 1500,
  ...more,
});

const daysAgo = (days: number) => new Date(Date.now() - days * 86_400_000).toISOString();

const look = async (meters: SkillMeter[], on = true) => {
  ipc.on = on;
  ipc.meters = meters;
  await act(async () => {
    await lookSkillMeters();
  });
};

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
  ipc.on = true;
  ipc.meters = [];
  ipc.state = null;
  ipc.hold = null;
});

afterEach(async () => {
  cleanup();
  await look([]);
});

describe("the use of a skill on its card", () => {
  it("says how many times, when last, and that the agent and you chose it", async () => {
    ipc.meters = [meter({ uses: 5, byAgent: 3, byPerson: 2, last: daysAgo(2) })];
    render(<SkillUse name="deploy/SKILL.md" />);
    expect(await screen.findByText("Use")).toBeTruthy();
    expect(
      screen.getByText("5 times in 30 days · last 2 days ago · the agent chose 3, you 2"),
    ).toBeTruthy();
  });

  it("says it was all the agent's choice, or all typed by you", async () => {
    ipc.meters = [meter({ uses: 4, byAgent: 4, last: daysAgo(1) })];
    const first = render(<SkillUse name="deploy" />);
    expect(await screen.findByText(/4 times in 30 days.*all chosen by the agent/)).toBeTruthy();
    first.unmount();
    await look([meter({ uses: 1, byPerson: 1, last: daysAgo(0) })]);
    render(<SkillUse name="deploy" />);
    expect(await screen.findByText(/1 time in 30 days.*typed by you/)).toBeTruthy();
    expect(screen.queryByText(/chosen by the agent/)).toBeNull();
  });

  it("says a skill with no use was not used in 30 days", async () => {
    ipc.meters = [meter()];
    render(<SkillUse name="deploy" />);
    expect(await screen.findByText("Not used in 30 days")).toBeTruthy();
  });

  it("says it in Spanish too", async () => {
    adopt("es");
    ipc.meters = [meter()];
    render(<SkillUse name="deploy" />);
    expect(await screen.findByText("Sin uso en 30 días")).toBeTruthy();
    expect(screen.getByText("Uso")).toBeTruthy();
    expect(screen.getByText("En contexto")).toBeTruthy();
  });

  it("says where Tisty cannot see its use", async () => {
    ipc.meters = [meter({ uses: 2, byAgent: 2, last: daysAgo(1), unseenIn: ["Cursor"] })];
    render(<SkillUse name="deploy" />);
    expect(await screen.findByText("Tisty cannot see its use in Cursor")).toBeTruthy();
  });

  it("shows the cost row with the tokens it always takes and takes more when used", async () => {
    ipc.meters = [meter({ alwaysTokens: 1200, onUseTokens: 15000 })];
    render(<SkillUse name="deploy" />);
    expect(await screen.findByText("In context")).toBeTruthy();
    expect(
      screen.getByText("about 1,200 tokens always · about 15,000 more when used"),
    ).toBeTruthy();
  });

  it("shows nothing when measuring is off or no meter matches", async () => {
    ipc.meters = [meter()];
    ipc.on = false;
    const off = render(<SkillUse name="deploy" />);
    await waitFor(() => expect(ipc.calls.some((c) => c.cmd === "agent_skill_meters")).toBe(true));
    await act(async () => {});
    expect(screen.queryByText("Use")).toBeNull();
    expect(screen.queryByText("In context")).toBeNull();
    off.unmount();
    await look([meter({ skill: "other" })]);
    render(<SkillUse name="deploy" />);
    await act(async () => {});
    expect(screen.queryByText("Use")).toBeNull();
  });
});

describe("the helpers of the skill meter", () => {
  it("matches the first folder of a name, ignoring case", () => {
    const one = meter({ skill: "Deploy" });
    expect(meterFor([one], "deploy/SKILL.md")).toBe(one);
    expect(meterFor([one], "DEPLOY/notes.md")).toBe(one);
    expect(meterFor([one], "other/SKILL.md")).toBeUndefined();
    expect(meterFor([one], "")).toBeUndefined();
    expect(skillKey("  /My Skill!")).toBe("myskill");
  });

  it("counts a skill as unused only when nothing hides its use", () => {
    expect(unused(meter())).toBe(true);
    expect(unused(meter({ uses: 1 }))).toBe(false);
    expect(unused(meter({ unseenIn: ["Cursor"] }))).toBe(false);
    expect(unseenSaid(meter())).toBeNull();
    expect(unseenSaid(meter({ unseenIn: ["Cursor", "Kiro"] }))).toBe(
      "Tisty cannot see its use in Cursor, Kiro",
    );
  });

  it("formats uses and cost as plain sentences", () => {
    expect(usesSaid(meter())).toBe("Not used in 30 days");
    expect(usesSaid(meter({ uses: 1, last: daysAgo(0) }))).toBe("1 time in 30 days · last today");
    expect(costSaid(meter({ alwaysTokens: 5, onUseTokens: 7 }))).toBe(
      "about 5 tokens always · about 7 more when used",
    );
  });
});

const STEP = 12;

const file = (name: string): Filed => ({
  id: `id-${name}`,
  file: name,
  title: name,
  folder: "H",
  archived: false,
  away: false,
  wrote: "2026-11-19T10:00:00Z",
});

const rowOfSkill = (name: string): [string, AgentRow] => [
  name,
  {
    file: name,
    everyone: false,
    kind: "skill",
    level: "claude",
    name: `${name}/SKILL.md`,
    label: name,
    skill: null,
  },
];

function Home() {
  const docs = ["alpha", "beta", "gamma", "delta"].map(file);
  const rows = new Map(docs.map((one) => rowOfSkill(one.file)));
  return (
    <ul>
      <HomeSkills
        top="H"
        depth={1}
        step={STEP}
        papers={{
          folders: [
            {
              id: "H",
              name: "desk",
              parent: null,
              icon: null,
              color: null,
              holds: 0,
              archived: false,
              away: false,
            },
          ],
          docs,
        }}
        rows={rows}
        folders={false}
        rest={null}
        rowOf={(key) => ({ "data-row": key }) as never}
        paper={(one) => <li key={one.id}>{one.title}</li>}
        skill={() => null}
        sections={{ shut: () => false, turn: () => {} }}
      />
    </ul>
  );
}

describe("the unused skills line in Skills", () => {
  const idle = [
    meter({ skill: "alpha" }),
    meter({ skill: "beta" }),
    meter({ skill: "gamma", uses: 3 }),
    meter({ skill: "delta", unseenIn: ["Cursor"] }),
  ];

  it("counts the skills with no use, leaves out one that is used or unseen, and narrows on press", async () => {
    ipc.meters = idle;
    render(<Home />);
    const line = await screen.findByRole("button", { name: "2 skills not used in 30 days" });
    expect(line.getAttribute("aria-pressed")).toBe("false");
    for (const name of ["alpha", "beta", "gamma", "delta"])
      expect(screen.getByText(name)).toBeTruthy();
    fireEvent.click(line);
    expect(line.getAttribute("aria-pressed")).toBe("true");
    expect(screen.getByText("alpha")).toBeTruthy();
    expect(screen.getByText("beta")).toBeTruthy();
    expect(screen.queryByText("gamma")).toBeNull();
    expect(screen.queryByText("delta")).toBeNull();
    fireEvent.click(line);
    expect(line.getAttribute("aria-pressed")).toBe("false");
    expect(screen.getByText("gamma")).toBeTruthy();
    expect(screen.getByText("delta")).toBeTruthy();
  });

  it("says one skill in the singular and draws no line when none is idle", async () => {
    ipc.meters = [meter({ skill: "alpha" }), meter({ skill: "beta", uses: 1 })];
    const first = render(<Home />);
    expect(await screen.findByRole("button", { name: "1 skill not used in 30 days" })).toBeTruthy();
    first.unmount();
    await look([meter({ skill: "alpha", uses: 2 })]);
    render(<Home />);
    await act(async () => {});
    expect(screen.queryByRole("button", { name: /not used in 30 days/ })).toBeNull();
  });

  it("is hidden when measuring is off", async () => {
    ipc.meters = idle;
    ipc.on = false;
    render(<Home />);
    await waitFor(() => expect(ipc.calls.some((c) => c.cmd === "agent_skill_use")).toBe(true));
    await act(async () => {});
    expect(screen.queryByRole("button", { name: /not used in 30 days/ })).toBeNull();
    expect(screen.getByText("gamma")).toBeTruthy();
  });
});

describe("the measuring switch in the Agents card", () => {
  const state = (more: Partial<AgentsState> = {}): AgentsState => ({
    folder: "A",
    held: 0,
    consented: true,
    allOn: true,
    assistants: [{ id: "claude", name: "Claude", on: true }],
    ...more,
  });
  const shown = () =>
    render(
      <LiveRows>
        {(cards) => <AgentsSettings fail={cards.fail} quietly={cards.quietly} />}
      </LiveRows>,
    );

  it("turns measuring off with agent_skill_use_set and {on:false}", async () => {
    ipc.state = state();
    shown();
    const knob = await screen.findByRole("switch", { name: "Measure the use of hooks and skills" });
    await waitFor(() => expect(knob.getAttribute("aria-checked")).toBe("true"));
    expect(knob.closest('[data-setting="measure"]')).toBeTruthy();
    await userEvent.click(knob);
    await waitFor(() =>
      expect(ipc.calls.find((c) => c.cmd === "agent_skill_use_set")?.args).toEqual({ on: false }),
    );
    await waitFor(() => expect(knob.getAttribute("aria-checked")).toBe("false"));
  });

  it("is absent until the folder is brought and agreed", async () => {
    ipc.state = state({ consented: false });
    shown();
    await screen.findByText("I found Claude on this computer.");
    expect(
      screen.queryByRole("switch", { name: "Measure the use of hooks and skills" }),
    ).toBeNull();
  });
});

const HEAD = "---\nagent: global/skill/pr/SKILL.md\n---\n";
const text = (name: string, about: string, body = "Do it.\n", more = "") =>
  `${HEAD}---\nname: ${name}\ndescription: ${about}\n${more}---\n${body}`;
const lines = (count: number) => `${Array.from({ length: count }, (_, i) => `l${i}`).join("\n")}\n`;

const skillDoc = (more: Partial<AgentDoc> = {}): AgentDoc =>
  ({
    kind: "skill",
    level: "claude",
    named: "Claude",
    name: "pr/SKILL.md",
    label: "pr",
    here: "here",
    places: [{ at: "/home/me/.claude/skills/pr/SKILL.md" }],
    ...more,
  }) as unknown as AgentDoc;

const FOLDER = "Your agents find this skill by its folder, pr: keep the same name.";
const LONG = (n: string) => `Its description is ${n} characters long; the limit is 1,024.`;
const BODY = (n: string) => `Its body is ${n} lines long; past 500 it is better split into files.`;
const NEVER =
  "The agent has never chosen it by itself: its description may not say when to use it.";

describe("the checks of a skill", () => {
  const doc = skillDoc();
  const clean = text("pr", "Opens a PR");

  it("says nothing of a clean skill", () => {
    expect(skillChecks(doc, clean)).toEqual([]);
    expect(skillChecks(doc, clean, meter({ uses: 2, byAgent: 2 }))).toEqual([]);
  });

  it("says a name that is not its folder, and only then", () => {
    expect(skillChecks(doc, text("other", "x"))).toEqual([FOLDER]);
    expect(skillChecks(skillDoc({ name: "SKILL.md" }), text("other", "x"))).toEqual([]);
  });

  it("says a description past 1,024 characters, counting code points", () => {
    expect(skillChecks(doc, text("pr", "a".repeat(1024)))).toEqual([]);
    expect(skillChecks(doc, text("pr", "a".repeat(1025)))).toEqual([LONG("1,025")]);
    expect(skillChecks(doc, text("pr", "😀".repeat(1024)))).toEqual([]);
    expect(skillChecks(doc, text("pr", "😀".repeat(1025)))).toEqual([LONG("1,025")]);
  });

  it("says a body past 500 lines, not counting the final line break", () => {
    expect(skillChecks(doc, text("pr", "x", lines(500)))).toEqual([]);
    expect(skillChecks(doc, text("pr", "x", lines(501)))).toEqual([BODY("501")]);
    expect(skillChecks(doc, text("pr", "x", lines(501).trimEnd()))).toEqual([BODY("501")]);
    expect(skillChecks(doc, text("pr", "x", lines(500).trimEnd()))).toEqual([]);
  });

  it("counts a body with CRLF breaks the same way", () => {
    const crlf = (n: number) => lines(n).replace(/\n/g, "\r\n");
    expect(skillChecks(doc, text("pr", "x", crlf(500)))).toEqual([]);
    expect(skillChecks(doc, text("pr", "x", crlf(501)))).toEqual([BODY("501")]);
    expect(skillChecks(doc, text("pr", "x", crlf(501).trimEnd()))).toEqual([BODY("501")]);
    expect(skillChecks(doc, text("pr", "x", ""))).toEqual([]);
  });

  it("says each one alone and all together", () => {
    expect(skillChecks(doc, text("o", "a".repeat(1025), lines(501)))).toEqual([
      FOLDER,
      LONG("1,025"),
      BODY("501"),
    ]);
  });

  it("says nothing when the header has trouble or the file is not a skill", () => {
    expect(skillChecks(doc, `${HEAD}Do it.\n`)).toEqual([]);
    expect(skillChecks(doc, `${HEAD}---\nname: other\n---\nDo it.\n`)).toEqual([]);
    expect(skillChecks(doc, `${HEAD}---\nname: other\ndescription: x\n`)).toEqual([]);
    expect(skillChecks(skillDoc({ kind: "rule", name: "pr/CLAUDE.md" }), text("o", "x"))).toEqual(
      [],
    );
  });
});

describe("a skill the agent never chose", () => {
  const doc = skillDoc();
  const plain = text("pr", "Opens a PR");
  const typed = meter({ skill: "pr", uses: 3, byPerson: 3 });

  it("is said when only the person used it", () => {
    expect(skillChecks(doc, plain, typed)).toEqual([NEVER]);
    expect(neverChosen(typed, "---\nname: pr\n---\n")).toBe(true);
  });

  it("is not said with any use by the agent, none at all, or an unseen place", () => {
    expect(skillChecks(doc, plain, meter({ uses: 4, byAgent: 1, byPerson: 3 }))).toEqual([]);
    expect(skillChecks(doc, plain, meter())).toEqual([]);
    expect(skillChecks(doc, plain, { ...typed, unseenIn: ["Cursor"] })).toEqual([]);
    expect(skillChecks(doc, plain)).toEqual([]);
  });

  it("is not said when the header keeps the agent from choosing it", () => {
    for (const on of ["true", '"true"', "'true'", "true # by hand", "true   "])
      expect(
        skillChecks(doc, text("pr", "x", "Do it.\n", `disable-model-invocation: ${on}\n`), typed),
      ).toEqual([]);
    expect(
      skillChecks(doc, text("pr", "x", "Do it.\n", "disable-model-invocation: false\n"), typed),
    ).toEqual([NEVER]);
    expect(
      skillChecks(doc, text("pr", "x", "Do it.\n", "disable-model-invocation: truer\n"), typed),
    ).toEqual([NEVER]);
  });

  it("is drawn on the card only while measuring and on this computer", async () => {
    ipc.meters = [meter({ skill: "pr", uses: 3, byPerson: 3 })];
    const on = render(<SkillChecks doc={doc} body={plain} />);
    expect(await screen.findByText(NEVER)).toBeTruthy();
    on.unmount();
    render(<SkillChecks doc={skillDoc({ here: "otherComputer" })} body={plain} />);
    await act(async () => {});
    expect(screen.queryByText(NEVER)).toBeNull();
    cleanup();
    await look(ipc.meters as SkillMeter[], false);
    render(<SkillChecks doc={doc} body={plain} />);
    await act(async () => {});
    expect(screen.queryByText(NEVER)).toBeNull();
  });
});

describe("the checks on the card", () => {
  it("draws each as an amber line", async () => {
    const view = render(<SkillChecks doc={skillDoc()} body={text("o", "a".repeat(1025))} />);
    const first = await screen.findByText(FOLDER);
    expect(screen.getByText(LONG("1,025"))).toBeTruthy();
    expect(first.closest("div")?.className).toContain("text-hue-amber");
    view.unmount();
  });

  it("draws no container at all for a clean skill", async () => {
    const view = render(<SkillChecks doc={skillDoc()} body={text("pr", "Opens a PR")} />);
    await act(async () => {});
    expect(view.container.innerHTML).toBe("");
  });
});

function Probe() {
  return <p>{useSkillUse() ? "measuring" : "not measuring"}</p>;
}

const told = { n: 0 };
function Count() {
  useSkillUse();
  told.n += 1;
  return null;
}

describe("the measuring switch reaches every reader at once", () => {
  afterEach(async () => {
    ipc.hold = null;
    ipc.on = true;
    await act(async () => {
      await lookSkillUse();
    });
  });

  it("shows off with no focus event after measureSkills(false)", async () => {
    render(<Probe />);
    expect(await screen.findByText("measuring")).toBeTruthy();
    await act(async () => {
      await measureSkills(false);
    });
    expect(screen.getByText("not measuring")).toBeTruthy();
    await act(async () => {
      await measureSkills(true);
    });
    expect(screen.getByText("measuring")).toBeTruthy();
  });

  it("does not bring the old value back from a read begun before the write", async () => {
    render(<Probe />);
    expect(await screen.findByText("measuring")).toBeTruthy();
    let release = () => {};
    ipc.hold = (seen) =>
      new Promise((done) => {
        release = () => done(seen);
      });
    let reading = Promise.resolve();
    act(() => {
      reading = lookSkillUse();
    });
    await act(async () => {
      await measureSkills(false);
    });
    expect(screen.getByText("not measuring")).toBeTruthy();
    ipc.hold = null;
    await act(async () => {
      release();
      await reading;
    });
    await act(async () => {});
    expect(screen.getByText("not measuring")).toBeTruthy();
    expect(ipc.on).toBe(false);
  });

  it("re-reads after a write that landed during a read, and tells once per change", async () => {
    told.n = 0;
    render(<Count />);
    await act(async () => {
      await lookSkillUse();
    });
    let release = () => {};
    ipc.hold = (seen) =>
      new Promise((done) => {
        release = () => done(seen);
      });
    let reading = Promise.resolve();
    act(() => {
      reading = lookSkillUse();
    });
    const before = ipc.calls.filter((c) => c.cmd === "agent_skill_use").length;
    act(() => {
      void lookSkillUse(false);
    });
    ipc.on = false;
    ipc.hold = null;
    await act(async () => {
      release();
      await reading;
    });
    await act(async () => {});
    expect(ipc.calls.filter((c) => c.cmd === "agent_skill_use").length).toBe(before + 1);
    const after = told.n;
    await act(async () => {
      await lookSkillUse(false);
      await lookSkillUse();
    });
    expect(told.n).toBe(after);
  });
});
