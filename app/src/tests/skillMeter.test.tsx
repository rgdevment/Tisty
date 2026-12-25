import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AgentRow, AgentsState } from "../agentsSync";
import type { Filed } from "../core";
import { lookSkillUse, useSkillUse } from "../hookMeter";
import { adopt } from "../locales";
import {
  lookSkillMeters,
  measureSkills,
  meterFor,
  type SkillMeter,
  skillKey,
  unused,
} from "../skillMeter";
import AgentsSettings from "../ui/AgentsSettings";
import IdleSkills from "../ui/IdleSkills";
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
  const drawn = docs.map((doc) => ({ doc }));
  return (
    <ul>
      <IdleSkills
        drawn={drawn}
        rows={rows}
        rowKey="skills:unused"
        rowOf={(key) => ({ "data-row": key }) as never}
        depth={1}
        step={STEP}
      >
        {(idle) =>
          drawn
            .filter((one) => !idle || idle(one))
            .map((one) => <li key={one.doc.id}>{one.doc.title}</li>)
        }
      </IdleSkills>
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
