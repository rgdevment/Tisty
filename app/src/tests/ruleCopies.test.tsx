import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { AgentDoc, Place } from "../agentDocs";
import type { CopyPlan } from "../agentsSync";
import { adopt } from "../locales";
import { AGENTS_CHANGED } from "../ui/AgentsKeeper";
import RuleCopies from "../ui/RuleCopies";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  answer: (_cmd: string, _args: Record<string, unknown>): Promise<unknown> => Promise.resolve(null),
  copy: (_text: string): Promise<void> => Promise.resolve(),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return ipc.answer(cmd, args ?? {});
  },
}));

vi.mock("../core", async (real) => ({
  ...(await real<typeof import("../core")>()),
  copied: (text: string) => {
    ipc.calls.push({ cmd: "copied", args: { text } });
    return ipc.copy(text);
  },
}));

const BODY = "---\nagent: global/rule/style.md\n---\n# Style\nShort answers.\n";
const TEXT = "# Style\nShort answers.";

const place = (state: "synced" | "fronted"): Place => ({
  assistant: "claude",
  named: "Claude",
  at: "/home/me/.claude/rules/style.md",
  said: { state } as Place["said"],
  shared: 1,
  changed: null,
  bytes: null,
  kept: [],
  heldBy: [],
  clash: false,
  theirs: null,
  readers: [],
  folder: "",
});

const card = (more: Partial<AgentDoc> = {}): AgentDoc => ({
  kind: "rule",
  level: "global",
  named: null,
  name: "style.md",
  label: "style.md",
  code: false,
  folderOff: false,
  here: "applied",
  print: "p1",
  proposal: null,
  called: { title: "style.md", of: { is: "mine" } },
  rivals: [],
  places: [place("synced")],
  own: { about: null, fields: [], raw: null },
  missed: [],
  unasked: [],
  absent: [],
  copyTo: [],
  clipboard: false,
  ...more,
});

const shown = (doc: AgentDoc) => {
  const failed = vi.fn();
  render(<RuleCopies doc={doc} file="style-file.md" body={BODY} failed={failed} />);
  return failed;
};

const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

beforeEach(() => {
  cleanup();
  adopt("en");
  ipc.calls = [];
  ipc.answer = () => Promise.resolve(null);
  ipc.copy = () => Promise.resolve();
});

const plan = (more: Partial<CopyPlan> = {}): CopyPlan => ({
  path: "~/.codex/AGENTS.md",
  adds: TEXT,
  made: false,
  already: false,
  outside: false,
  ...more,
});

const planned = (answer: CopyPlan) => {
  ipc.answer = (cmd) =>
    Promise.resolve(cmd === "agent_rule_copy_plan" ? answer : { id: "made", title: "AGENTS.md" });
};

describe("the copies of a rule for all your agents", () => {
  it("shows what goes where first and sends the copy only after Add, with the text it showed", async () => {
    const changed = vi.fn();
    window.addEventListener(AGENTS_CHANGED, changed);
    planned(plan({ path: "~/.dsh/AGENTS.md" }));
    shown(card({ copyTo: ["codex", "dsh"] }));
    expect(screen.queryByRole("button", { name: "Copy for Cursor" })).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Copy to DeepSeek Harness's rule" }));
    await screen.findByText("This text goes at the end of ~/.dsh/AGENTS.md:");
    expect(sent("agent_rule_copy_plan").map((one) => one.args)).toEqual([
      { file: "style-file.md", to: "dsh" },
    ]);
    expect(screen.getByText(/Short answers\./).textContent).toBe(TEXT);
    expect(sent("agent_rule_copy")).toEqual([]);
    expect(changed).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "Add to DeepSeek Harness's rule" }));
    await screen.findByText("Added to DeepSeek Harness's rule, as an edit of yours.");
    expect(sent("agent_rule_copy").map((one) => one.args)).toEqual([
      { file: "style-file.md", to: "dsh", seen: TEXT },
    ]);
    expect(changed).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("button", { name: /^Add to/ })).toBeNull();
    window.removeEventListener(AGENTS_CHANGED, changed);
  });

  it("says a file is new when the copy makes it", async () => {
    planned(plan({ made: true, path: "~/.copilot/copilot-instructions.md" }));
    shown(card({ copyTo: ["copilot"] }));
    fireEvent.click(screen.getByRole("button", { name: "Copy to Copilot's rule" }));
    await screen.findByText("This text starts ~/.copilot/copilot-instructions.md, a new file:");
    expect(screen.getByText(/It is an edit of yours/)).toBeTruthy();
  });

  it("closes the preview on Cancel and writes nothing", async () => {
    planned(plan());
    shown(card({ copyTo: ["codex"] }));
    fireEvent.click(screen.getByRole("button", { name: "Copy to Codex's rule" }));
    await screen.findByText("This text goes at the end of ~/.codex/AGENTS.md:");
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(screen.queryByText(/This text goes at the end/)).toBeNull();
    expect(screen.queryByRole("button", { name: /^Add to/ })).toBeNull();
    expect(sent("agent_rule_copy")).toEqual([]);
  });

  it("only says the text is already there when the rule already holds it, with no Add", async () => {
    planned(plan({ already: true }));
    shown(card({ copyTo: ["codex"] }));
    fireEvent.click(screen.getByRole("button", { name: "Copy to Codex's rule" }));
    await screen.findByText("~/.codex/AGENTS.md already holds this text, whole.");
    expect(screen.queryByRole("button", { name: /^Add to/ })).toBeNull();
    expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull();
    expect(sent("agent_rule_copy")).toEqual([]);
  });

  it("says the file already exists outside Tisty, with its path and no Add", async () => {
    planned(plan({ outside: true }));
    shown(card({ copyTo: ["codex"] }));
    fireEvent.click(screen.getByRole("button", { name: "Copy to Codex's rule" }));
    await screen.findByText(/~\/\.codex\/AGENTS\.md already exists outside Tisty/);
    expect(screen.queryByRole("button", { name: /^Add to/ })).toBeNull();
    expect(screen.queryByText(/This text goes at the end/)).toBeNull();
    expect(sent("agent_rule_copy")).toEqual([]);
  });

  it("speaks Spanish", async () => {
    adopt("es");
    planned(plan());
    shown(card({ copyTo: ["codex"] }));
    fireEvent.click(screen.getByRole("button", { name: "Copiar a la regla de Codex" }));
    await screen.findByText(/Este texto va al final de/);
    fireEvent.click(screen.getByRole("button", { name: "Agregar a la regla de Codex" }));
    await screen.findByText("Se sumó a la regla de Codex, como una edición tuya.");
  });

  it("copies the text without its front for Cursor and says where to paste it", async () => {
    shown(card({ clipboard: true }));
    fireEvent.click(screen.getByRole("button", { name: "Copy for Cursor" }));
    await screen.findByText("Copied. Paste it in Cursor, in Customize › Rules.");
    expect(sent("copied").map((one) => one.args.text)).toEqual([TEXT]);
    expect(sent("agent_rule_copy")).toEqual([]);
  });

  it("offers its text when a copy is not for an agent, and says it was copied", async () => {
    shown(card({ places: [place("fronted")] }));
    expect(screen.queryByRole("button", { name: /Copy to/ })).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Copy its text" }));
    await screen.findByText("Copied.");
    expect(sent("copied").map((one) => one.args.text)).toEqual([TEXT]);
  });

  it("draws nothing when no agent misses the rule and no copy is fronted", () => {
    const { container } = render(<RuleCopies doc={card()} file="f" body={BODY} failed={vi.fn()} />);
    expect(container.textContent).toBe("");
  });

  it("hands a refused plan to the card and shows no preview", async () => {
    ipc.answer = () => Promise.reject(new Error("agentNoPlace"));
    const failed = shown(card({ copyTo: ["codex"] }));
    fireEvent.click(screen.getByRole("button", { name: "Copy to Codex's rule" }));
    await waitFor(() => expect(failed).toHaveBeenCalledTimes(1));
    expect(screen.queryByText(/This text goes at the end/)).toBeNull();
    expect(screen.queryByRole("status")).toBeNull();
  });

  it("closes the preview and hands a refused Add to the card, saying nothing was added", async () => {
    ipc.answer = (cmd) =>
      cmd === "agent_rule_copy_plan"
        ? Promise.resolve(plan())
        : Promise.reject(new Error("agentRuleMoved"));
    const failed = shown(card({ copyTo: ["codex"] }));
    fireEvent.click(screen.getByRole("button", { name: "Copy to Codex's rule" }));
    await screen.findByText("This text goes at the end of ~/.codex/AGENTS.md:");
    fireEvent.click(screen.getByRole("button", { name: "Add to Codex's rule" }));
    await waitFor(() => expect(failed).toHaveBeenCalledTimes(1));
    expect(screen.queryByText(/This text goes at the end/)).toBeNull();
    expect(screen.queryByRole("button", { name: /^Add to/ })).toBeNull();
    expect(screen.queryByRole("status")).toBeNull();
  });

  it("hands a failed clipboard to the card and says nothing was copied", async () => {
    ipc.copy = () => Promise.reject(new Error("denied"));
    const failed = shown(card({ clipboard: true }));
    fireEvent.click(screen.getByRole("button", { name: "Copy for Cursor" }));
    await waitFor(() => expect(failed).toHaveBeenCalledTimes(1));
    expect(screen.queryByRole("status")).toBeNull();
  });
});

describe("where the copies are not drawn", () => {
  it.each([
    ["a skill", { kind: "skill" as const }],
    ["a rule of one agent", { level: "claude", named: "Claude" }],
  ])("draws nothing on %s though it says it misses readers", (_, more) => {
    const { container } = render(
      <RuleCopies
        doc={card({ ...more, copyTo: ["codex"], clipboard: true, places: [place("fronted")] })}
        file="f"
        body={BODY}
        failed={vi.fn()}
      />,
    );
    expect(container.textContent).toBe("");
    expect(sent("agent_rule_copy")).toEqual([]);
  });
});
