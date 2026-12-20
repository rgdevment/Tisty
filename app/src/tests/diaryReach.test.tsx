import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { DiaryPolicy } from "../api/documents";
import { adopt, fill, t } from "../locales";
import AgentsDiary from "../ui/AgentsDiary";
import type { Run } from "../ui/Card";
import { IDLE } from "../ui/working";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  policy: null as unknown,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return Promise.resolve(ipc.policy);
  },
}));

const quietly: Run = (_card, work, then) => {
  void (typeof work === "function" ? work() : work).then(then);
};

const policy = (over: Partial<DiaryPolicy>): DiaryPolicy => ({
  agents: "closed",
  asksFrom: null,
  behind: [],
  asks: [],
  ...over,
});

const shown = async (said: DiaryPolicy) => {
  ipc.policy = said;
  render(<AgentsDiary busy={IDLE} quietly={quietly} fail={vi.fn()} />);
  await screen.findByRole("radiogroup", { name: t("agentsDiary") });
};

const asked = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
});

describe("the diary's reach in Settings", () => {
  it("offers ask only once the log can keep it, and says from when", async () => {
    await shown(policy({ asksFrom: "2027-02-01T00:00:00Z" }));
    const ask = screen.getByRole("radio", { name: t("diaryReachAsk") }) as HTMLInputElement;
    expect(ask.disabled).toBe(true);
    expect(screen.getByText(fill("diaryAskFrom", "February 1, 2027"))).toBeTruthy();
    const open = screen.getByRole("radio", { name: t("diaryReachOpen") });
    expect((open as HTMLInputElement).disabled).toBe(false);
    await userEvent.click(open);
    await waitFor(() =>
      expect(asked("diary_policy_set")).toEqual([
        { cmd: "diary_policy_set", args: { agents: "open" } },
      ]),
    );
  });

  it("names the computers still behind before the first word on a policy", async () => {
    await shown(policy({ behind: ["Portátil"] }));
    expect(
      (screen.getByRole("radio", { name: t("diaryReachAsk") }) as HTMLInputElement).disabled,
    ).toBe(true);
    expect(screen.getByText(fill("diaryAskBehind", "«Portátil»"))).toBeTruthy();
  });

  it("lets the person answer what the agents of a computer asked, and take a yes back", async () => {
    await shown(
      policy({
        agents: "ask",
        asks: [
          { id: "A1", doc: "Diario 2026", by: "Escritorio", at: "", answer: null },
          { id: "A2", doc: "Diario 2025", by: "Portátil", at: "", answer: "always" },
        ],
      }),
    );
    expect(screen.getByText(fill("diaryAskedBy", "Diario 2026", "Escritorio"))).toBeTruthy();
    expect(screen.getByText(fill("diaryAskLetIn", "Diario 2025", "Portátil"))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t("askOnce") }));
    await userEvent.click(screen.getByRole("button", { name: t("askStop") }));
    await waitFor(() =>
      expect(asked("doc_ask_answer").map((one) => one.args)).toEqual([
        { id: "A1", answer: "once" },
        { id: "A2", answer: "no" },
      ]),
    );
  });
});
