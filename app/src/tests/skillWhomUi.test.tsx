import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { AGENTS_CHANGED } from "../agentsSync";
import { adopt } from "../locales";
import { shortLeft } from "../skillMaking";
import SkillNew from "../ui/SkillNew";
import SkillsShort from "../ui/SkillsShort";
import SkillWhom from "../ui/SkillWhom";
import SkillWhomChange from "../ui/SkillWhomChange";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  plan: [] as unknown[],
  short: [] as unknown[],
  failing: null as null | { code: string; name?: string },
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "agents_skill_plan") return Promise.resolve(ipc.plan);
    if (cmd === "agents_skills_short") return Promise.resolve(ipc.short);
    if (ipc.failing) return Promise.reject(ipc.failing);
    if (cmd === "agents_skill_new") return Promise.resolve({ id: "d1", title: "x" });
    return Promise.resolve(null);
  },
}));

const calls = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const PLAN = [
  { folder: "~/.claude/skills/x", readers: ["Claude"], change: "+" },
  { folder: "~/.agents/skills/x", readers: ["Codex", "OpenCode"], change: "=" },
  { folder: "~/.kiro/skills/x", readers: ["Kiro"], change: "-" },
];

const radio = (name: RegExp) => screen.getByRole("radio", { name }) as HTMLInputElement;

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
  ipc.plan = [];
  ipc.short = [];
  ipc.failing = null;
  shortLeft.put([]);
});

describe("the three choices of for whom", () => {
  it("offers all your agents as the recommended one, only Claude Code and only the shared folder", () => {
    render(<SkillWhom name="x" from={null} whom="global" onWhom={() => {}} />);
    const radios = screen.getAllByRole("radio") as HTMLInputElement[];
    expect(radios.map((one) => one.checked)).toEqual([true, false, false]);
    expect(screen.getByText("All your agents")).toBeTruthy();
    expect(screen.getByText("Recommended")).toBeTruthy();
    expect(screen.getByText("Only Claude Code")).toBeTruthy();
    expect(screen.getByText("Only the shared folder")).toBeTruthy();
  });

  it("tells the choice picked and asks the plan for the one shown", async () => {
    const onWhom = vi.fn();
    render(<SkillWhom name="x" from="codex" whom="claude" onWhom={onWhom} />);
    await waitFor(() =>
      expect(calls("agents_skill_plan")[0]?.args).toEqual({
        name: "x",
        from: "codex",
        to: "claude",
      }),
    );
    fireEvent.click(radio(/Only the shared folder/));
    expect(onWhom).toHaveBeenCalledExactlyOnceWith("codex");
  });

  it("draws each row of the plan with its sign, folder, readers and what it means", async () => {
    ipc.plan = PLAN;
    render(<SkillWhom name="x" from="codex" whom="global" onWhom={() => {}} />);
    await screen.findByText("~/.claude/skills/x");
    const rows = screen.getAllByRole("listitem");
    expect(rows).toHaveLength(3);
    expect(rows[0].textContent).toContain("+");
    expect(rows[0].textContent).toContain("Claude");
    expect(rows[0].textContent).toContain("Written: a new copy");
    expect(rows[1].textContent).toContain("=");
    expect(rows[1].textContent).toContain("CodexOpenCode");
    expect(rows[1].textContent).toContain("Stays as it is");
    expect(rows[2].textContent).toContain("-");
    expect(rows[2].textContent).toContain("No longer written");
  });

  it("says no agent reads it when the plan is empty, and speaks Spanish", async () => {
    adopt("es");
    render(<SkillWhom name="x" from={null} whom="global" onWhom={() => {}} />);
    expect(await screen.findByText("Ningún agente de este equipo la lee todavía")).toBeTruthy();
    expect(screen.getByText("Solo Claude Code")).toBeTruthy();
  });
});

describe("making a skill", () => {
  const typed = async (name: string, about: string) => {
    const user = userEvent.setup();
    if (name) await user.type(screen.getByLabelText("Name"), name);
    if (about) await user.type(screen.getByLabelText("What it is for"), about);
  };
  const make = () => screen.getByRole("button", { name: "Create skill" }) as HTMLButtonElement;

  it("cannot create with a name that does not fit or no description", async () => {
    render(<SkillNew here={false} onMade={() => {}} onClose={() => {}} />);
    expect(make().disabled).toBe(true);
    await typed("-bad", "");
    expect(make().disabled).toBe(true);
    await userEvent.type(screen.getByLabelText("What it is for"), "   ");
    expect(make().disabled).toBe(true);
  });

  it("lowers the name as it is typed and enables when both are there", async () => {
    render(<SkillNew here={false} onMade={() => {}} onClose={() => {}} />);
    await typed("Pdf-Forms", "Fills forms");
    expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("pdf-forms");
    expect(make().disabled).toBe(false);
  });

  it("asks for the skill with its name, description, whom and where, and hands the document back", async () => {
    const onMade = vi.fn();
    render(<SkillNew here onMade={onMade} onClose={() => {}} />);
    expect(screen.getByText("Only on this computer.")).toBeTruthy();
    await typed("x", " Does x ");
    fireEvent.click(radio(/Only Claude Code/));
    fireEvent.click(make());
    await waitFor(() => expect(onMade).toHaveBeenCalledExactlyOnceWith({ id: "d1", title: "x" }));
    expect(calls("agents_skill_new")[0].args).toEqual({
      name: "x",
      about: "Does x",
      level: "claude",
      here: true,
    });
  });

  it("makes it for all your agents by default and says it is for every computer", async () => {
    render(<SkillNew here={false} onMade={() => {}} onClose={() => {}} />);
    expect(screen.getByText(/For all your computers/)).toBeTruthy();
    await typed("y", "Does y");
    fireEvent.click(make());
    await waitFor(() => expect(calls("agents_skill_new")).toHaveLength(1));
    expect(calls("agents_skill_new")[0].args).toMatchObject({ level: "global", here: false });
  });

  it("shows why the app refused and stays open", async () => {
    ipc.failing = { code: "agentSkillTaken", name: "x" };
    const onMade = vi.fn();
    render(<SkillNew here={false} onMade={onMade} onClose={() => {}} />);
    await typed("x", "d");
    fireEvent.click(make());
    expect(await screen.findByText("There is already a skill named x here")).toBeTruthy();
    expect(onMade).not.toHaveBeenCalled();
  });

  it("closes from Cancel", () => {
    const onClose = vi.fn();
    render(<SkillNew here={false} onMade={() => {}} onClose={onClose} />);
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(onClose).toHaveBeenCalledOnce();
  });
});

describe("changing for whom a skill is", () => {
  const save = () => screen.getByRole("button", { name: "Save" }) as HTMLButtonElement;

  it("starts on the current choice with Save off", () => {
    render(<SkillWhomChange file="f.md" name="x" level="dsh" onClose={() => {}} />);
    expect(screen.getByText("For whom is x")).toBeTruthy();
    expect(radio(/Only the shared folder/).checked).toBe(true);
    expect(save().disabled).toBe(true);
  });

  it("saves the new choice for the file and closes", async () => {
    const onClose = vi.fn();
    const heard = vi.fn();
    window.addEventListener(AGENTS_CHANGED, heard);
    render(<SkillWhomChange file="f.md" name="x" level="codex" onClose={onClose} />);
    fireEvent.click(radio(/All your agents/));
    expect(save().disabled).toBe(false);
    fireEvent.click(save());
    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    expect(calls("agents_skill_whom")[0].args).toEqual({ file: "f.md", level: "global" });
    expect(heard).toHaveBeenCalled();
    window.removeEventListener(AGENTS_CHANGED, heard);
  });

  it("starts on the choice it was asked to and stays open when refused", async () => {
    ipc.failing = { code: "agentSkillName" };
    const onClose = vi.fn();
    render(
      <SkillWhomChange file="f.md" name="x" level="claude" start="global" onClose={onClose} />,
    );
    expect(radio(/All your agents/).checked).toBe(true);
    fireEvent.click(save());
    expect(await screen.findByText(/lowercase letters, digits and dashes/)).toBeTruthy();
    expect(onClose).not.toHaveBeenCalled();
  });
});

describe("the notice of skills that do not reach Claude Code", () => {
  const SHORT = [
    { name: "a", file: "a.md", readers: ["Codex"] },
    { name: "b", file: "b.md", readers: [] },
  ];
  const drawn = () =>
    render(
      <ul>
        <SkillsShort depth={0} step={12} />
      </ul>,
    );

  it("draws nothing when none is short", async () => {
    drawn();
    await waitFor(() => expect(calls("agents_skills_short")).toHaveLength(1));
    expect(screen.queryByRole("status")).toBeNull();
  });

  it("counts the skills and offers to review them", async () => {
    ipc.short = SHORT;
    drawn();
    expect((await screen.findByRole("status")).textContent).toContain(
      "2 skills do not reach Claude Code.",
    );
    expect(screen.getByRole("button", { name: "Review" })).toBeTruthy();
  });

  it("says it in the singular and in Spanish", async () => {
    ipc.short = [SHORT[0]];
    drawn();
    expect((await screen.findByRole("status")).textContent).toContain(
      "1 skill does not reach Claude Code.",
    );
    adopt("es");
    drawn();
    expect((await screen.findAllByText("1 skill no llega a Claude Code.")).length).toBeGreaterThan(
      0,
    );
  });

  it("lists each skill with who reads it today", async () => {
    ipc.short = SHORT;
    drawn();
    fireEvent.click(await screen.findByRole("button", { name: "Review" }));
    expect(screen.getByRole("dialog").textContent).toContain("Read today by Codex.");
    expect(screen.getByText("a")).toBeTruthy();
    expect(screen.getByText("b")).toBeTruthy();
  });

  it("gives them all to every agent with their files and closes the review", async () => {
    ipc.short = SHORT;
    drawn();
    fireEvent.click(await screen.findByRole("button", { name: "Review" }));
    fireEvent.click(screen.getByRole("button", { name: "Give them to all" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(calls("agents_skills_to_all")[0].args).toEqual({ files: ["a.md", "b.md"] });
  });

  it("keeps what was left as it is, closes and does not draw the notice again", async () => {
    ipc.short = SHORT;
    drawn();
    fireEvent.click(await screen.findByRole("button", { name: "Review" }));
    fireEvent.click(screen.getByRole("button", { name: "Leave them as they are" }));
    await waitFor(() => expect(screen.queryByRole("status")).toBeNull());
    expect(shortLeft.current()).toEqual(["a.md", "b.md"]);
    expect(calls("agents_skills_to_all")).toHaveLength(0);
  });

  it("still warns of a new skill after others were left", async () => {
    shortLeft.put(["a.md"]);
    ipc.short = SHORT;
    drawn();
    expect((await screen.findByRole("status")).textContent).toContain("1 skill does not reach");
  });

  it("looks again when the agents change", async () => {
    drawn();
    await waitFor(() => expect(calls("agents_skills_short")).toHaveLength(1));
    ipc.short = SHORT;
    window.dispatchEvent(new Event(AGENTS_CHANGED));
    expect(await screen.findByRole("status")).toBeTruthy();
    expect(calls("agents_skills_short")).toHaveLength(2);
  });

  it("shows why the app refused when giving them to all and stays open", async () => {
    ipc.short = SHORT;
    ipc.failing = { code: "agentSkillName" };
    drawn();
    fireEvent.click(await screen.findByRole("button", { name: "Review" }));
    fireEvent.click(screen.getByRole("button", { name: "Give them to all" }));
    expect(await screen.findByText(/lowercase letters, digits and dashes/)).toBeTruthy();
    expect(screen.getByRole("dialog")).toBeTruthy();
  });
});
