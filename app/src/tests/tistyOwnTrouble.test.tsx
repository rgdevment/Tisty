import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { adopt } from "../locales";
import { ownOf } from "../tistyOwn";
import { TistyOwnCard } from "../ui/TistyOwn";
import { knownFor, skillsFor, wiredOne } from "./knownFor";

const mending = vi.hoisted(() => ({
  addExtras: vi.fn<(...args: unknown[]) => Promise<unknown>>(),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));

vi.mock("../agentsMending", async (original) => ({
  ...(await original<typeof import("../agentsMending")>()),
  addExtras: mending.addExtras,
}));

const claude = wiredOne("claude-code", {
  name: "Claude Code",
  wired: true,
  hooks: { on: false, at: "/home/someone/.claude/settings.json" },
});
const door = { on: true, called: "espino 3" };
const skills = skillsFor({
  on: false,
  landing: [
    {
      assistant: "claude",
      at: "/h/.claude/skills/tisty/SKILL.md",
      standing: "write",
      readers: ["claude"],
    },
  ],
});

beforeEach(() => {
  adopt("en");
  mending.addExtras.mockReset();
});

describe("the card of Tisty's own skills and hooks", () => {
  const drawn = (onHooks = vi.fn(), onClose = vi.fn()) => {
    render(
      <TistyOwnCard
        own={ownOf({ agent: door, agents: [claude], skills })}
        skills={skills}
        known={knownFor({ agent: door, agents: [claude] })}
        onHooks={onHooks}
        onClose={onClose}
      />,
    );
    return { onHooks, onClose };
  };

  it("writes nothing when it opens, closes or sends the person to Agents", async () => {
    const { onHooks, onClose } = drawn();
    await userEvent.click(screen.getByRole("button", { name: "See in Agents" }));
    expect(onClose).toHaveBeenCalledTimes(1);
    expect(onHooks).toHaveBeenCalledTimes(1);
    expect(mending.addExtras).not.toHaveBeenCalled();
  });

  it("shows no refusal and no way to turn anything on", async () => {
    drawn();
    await waitFor(() => expect(screen.getByRole("dialog")).toBeTruthy());
    expect(document.querySelector(".text-urgent")).toBeNull();
    expect(screen.queryByRole("button", { name: /Turn on/ })).toBeNull();
    expect(screen.queryByRole("status")).toBeNull();
    expect(mending.addExtras).not.toHaveBeenCalled();
  });
});
