import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { offeredHere } from "../agentsOffered";
import type { TistySkills } from "../agentsSync";
import type { Wired } from "../core";
import { adopt, fill, t } from "../locales";
import Rows, { partsLine, type RowProps } from "../ui/WiredRow";
import { skillsFor, wiredOne } from "./knownFor";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));

const AT = "/home/someone/.claude/settings.json";
const RAN = "2026-11-20T10:00:00Z";

const landing = [
  {
    assistant: "claude",
    at: "/h/.claude/skills/tisty/SKILL.md",
    standing: "write",
    readers: ["claude"],
  },
];

const claude = (more: Partial<Wired> = {}, hooks: Partial<NonNullable<Wired["hooks"]>> = {}) =>
  wiredOne("claude-code", {
    name: "Claude Code",
    wired: true,
    hooks: { on: true, at: AT, ...hooks },
    ...more,
  });

const gemini = (hooks: Partial<NonNullable<Wired["hooks"]>> = {}, more: Partial<Wired> = {}) =>
  wiredOne("gemini-cli", {
    name: "Gemini CLI",
    wired: true,
    hooks: { on: false, at: "/home/someone/.gemini/settings.json", ...hooks },
    ...more,
  });

const handlers = () => ({
  onJoin: vi.fn(),
  onHook: vi.fn(),
  onFix: vi.fn(),
  onComplete: vi.fn(),
  onLeave: vi.fn(),
  onForget: vi.fn(),
  onSkills: vi.fn(),
});

type More = Partial<Omit<RowProps, "one" | "hand">> & {
  hands?: (one: Wired) => string | undefined;
};

const drawn = (all: Wired[], more: More = {}) => {
  const on = handlers();
  render(<Rows all={all} held={false} paused={false} {...on} {...more} />);
  return on;
};

const open = () =>
  userEvent.click(screen.getByRole("button", { name: /^(Claude Code|Gemini CLI)/ }));

beforeEach(() => {
  adopt("en");
  window.localStorage.clear();
  offeredHere.put([]);
});

describe("the parts line of a joined row", () => {
  it("lists listening, hooks and skills from what is really there", () => {
    const skills = skillsFor({ on: true, landing });
    drawn([claude()], { skills });
    expect(screen.getByText("Listening · Hooks · Skills")).toBeTruthy();
  });

  it("leaves out the skills that are not on, and the hooks that are not running", () => {
    drawn([claude({}, { on: false })], { skills: skillsFor({ on: false, landing }) });
    expect(screen.getByText("Listening")).toBeTruthy();
  });

  it("counts the hooks the plugin brings but not skills that are off", () => {
    const skills = skillsFor({ on: false, landing });
    drawn([claude({}, { on: false, plugged: true })], { skills });
    expect(screen.getByText("Listening · Hooks")).toBeTruthy();
  });

  it("names only listening and hooks without skills", () => {
    drawn([claude()]);
    expect(screen.getByText("Listening · Hooks")).toBeTruthy();
  });

  it("does not count hooks that could not be read", () => {
    drawn([claude({}, { on: true, unread: true })]);
    expect(screen.getByText("Listening")).toBeTruthy();
  });

  it("builds it with partsLine", () => {
    expect(partsLine(claude(), skillsFor({ on: true, landing }))).toBe(
      "Listening · Hooks · Skills",
    );
    expect(partsLine(claude({}, { on: false }), null)).toBe("Listening");
    adopt("es");
    expect(partsLine(claude(), skillsFor({ on: true, landing }))).toBe("Escucha · Hooks · Skills");
  });
});

describe("the row of a joined agent", () => {
  it("is one button with the name and the parts line, closed, and nothing else", () => {
    drawn([claude()]);
    const head = screen.getByRole("button", { name: /^Claude Code/ });
    expect(head.getAttribute("aria-expanded")).toBe("false");
    expect(head.textContent).toContain("Listening · Hooks");
    expect(screen.getAllByRole("button")).toHaveLength(1);
    expect(screen.queryByRole("switch")).toBeNull();
  });

  it("has no Connected pill, last use, Disconnect, Detail or Complete", () => {
    drawn([claude({}, { ran: RAN })], { skills: skillsFor({ on: false, landing }) });
    expect(screen.queryByText("Connected to Tisty")).toBeNull();
    expect(screen.queryByText(/Last used/)).toBeNull();
    expect(screen.queryByRole("button", { name: "Disconnect" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Detail" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Complete" })).toBeNull();
  });

  it("opens and closes with the same press, and says so in aria-expanded", async () => {
    drawn([claude()]);
    const head = screen.getByRole("button", { name: /^Claude Code/ });
    await userEvent.click(head);
    expect(head.getAttribute("aria-expanded")).toBe("true");
    expect(screen.getAllByRole("switch")).toHaveLength(2);
    await userEvent.click(head);
    expect(head.getAttribute("aria-expanded")).toBe("false");
    expect(screen.queryByRole("switch")).toBeNull();
  });

  it("turns its chevron: rotated closed, plain open", async () => {
    drawn([claude()]);
    const head = screen.getByRole("button", { name: /^Claude Code/ });
    const chevron = () => head.querySelector("svg") as SVGElement;
    expect(chevron().getAttribute("class")).toContain("-rotate-90");
    await userEvent.click(head);
    expect(chevron().getAttribute("class")).not.toContain("rotate");
  });

  it("does not repeat the sentence about what the parts do", async () => {
    drawn([claude()]);
    await open();
    expect(screen.queryByText(t("wiredPartsWhat"))).toBeNull();
  });

  it("shows an amber dot beside the name only when the agent asks for something", () => {
    const quiet = render(<Rows all={[claude()]} held={false} paused={false} {...handlers()} />);
    expect(quiet.container.querySelector(".bg-hue-amber")).toBeNull();
    quiet.unmount();
    const asking = render(
      <Rows
        all={[claude({}, { lacksBefore: true })]}
        held={false}
        paused={false}
        {...handlers()}
      />,
    );
    expect(asking.container.querySelector("span.bg-hue-amber")).not.toBeNull();
  });

  it("shows the file of a row that is not joined, and not of a joined one", () => {
    drawn([wiredOne("cursor", { name: "Cursor" }), claude()]);
    expect(screen.getByText("/home/someone/cursor.json")).toBeTruthy();
    expect(screen.queryByText("/home/someone/claude-code.json")).toBeNull();
  });

  it("keeps Connect to Tisty and By hand on one that is not joined", () => {
    drawn([wiredOne("cursor", { name: "Cursor" })]);
    expect(screen.getByRole("button", { name: "Connect to Tisty" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "How to connect it by hand" }).textContent).toBe(
      "By hand",
    );
  });

  it("says it in Spanish", () => {
    adopt("es");
    drawn([claude()]);
    expect(screen.getByText("Escucha · Hooks")).toBeTruthy();
  });
});

describe("the last use of the hooks, in the detail", () => {
  it("says when they last ran", async () => {
    drawn([claude({}, { ran: RAN })]);
    expect(screen.queryByText(/^Last used: /)).toBeNull();
    await open();
    expect(screen.getByText(/^Last used: /)).toBeTruthy();
    expect(screen.queryByText("No sessions yet")).toBeNull();
  });

  it("says No sessions yet without the amber class when there is no stamp", async () => {
    drawn([claude()]);
    await open();
    const never = screen.getByText("No sessions yet");
    expect(never.className).not.toContain("text-hue-amber");
    expect(never.closest("[class*=text-hue-amber]")).toBeNull();
  });

  it("says the pause in Door apart from the last use", async () => {
    drawn([claude({}, { ran: RAN })], { paused: true });
    await open();
    expect(screen.getByText(t("wiredHooksPausedAll"))).toBeTruthy();
    expect(screen.getByText(/^Last used: /)).toBeTruthy();
  });

  it("says nothing of the last use for an agent in WSL", async () => {
    drawn([claude({ place: "Ubuntu", id: "wsl:Ubuntu:claude-code" }, { ran: RAN })]);
    await open();
    expect(screen.queryByText(/Last used/)).toBeNull();
    expect(screen.queryByText("No sessions yet")).toBeNull();
  });

  it("says nothing of it when no hooks run", async () => {
    drawn([claude({}, { on: false })]);
    await open();
    expect(screen.queryByText("No sessions yet")).toBeNull();
    expect(screen.queryByText(/Last used/)).toBeNull();
  });

  it("says it in Spanish", async () => {
    adopt("es");
    const { unmount } = render(
      <Rows all={[claude({}, { ran: RAN })]} held={false} paused={false} {...handlers()} />,
    );
    await open();
    expect(screen.getByText(/^Último uso: /)).toBeTruthy();
    unmount();
    render(<Rows all={[claude()]} held={false} paused={false} {...handlers()} />);
    await open();
    expect(screen.getByText("Aún sin sesiones")).toBeTruthy();
  });
});

describe("the detail", () => {
  const state = async (one: Wired, more: More = {}) => {
    drawn([one], more);
    await open();
  };

  const switchOf = (name: string) => screen.getByRole("switch", { name }) as HTMLButtonElement;

  it("has two switches, listening and hooks, both on for a row with hooks on", async () => {
    await state(claude());
    expect(screen.getAllByRole("switch")).toHaveLength(2);
    expect(switchOf("Listening for Claude Code").getAttribute("aria-checked")).toBe("true");
    expect(switchOf("Hooks for Claude Code").getAttribute("aria-checked")).toBe("true");
  });

  it("names the file the agent reads in the listening part", async () => {
    await state(claude());
    expect(
      screen.getByText(fill("wiredListenSaid", "/home/someone/claude-code.json")),
    ).toBeTruthy();
  });

  it("shows what the agent wrote when it has said it", async () => {
    drawn([claude()], { hands: () => "27 filed" });
    expect(screen.queryByText("27 filed")).toBeNull();
    await open();
    expect(screen.getByText("27 filed")).toBeTruthy();
  });

  it("shows where Tisty wrote its own hooks", async () => {
    await state(claude());
    expect(screen.getByText(fill("wiredHooksMine", AT))).toBeTruthy();
  });

  it("shows the hooks Tisty has not added, with the switch off", async () => {
    await state(claude({}, { on: false }));
    expect(screen.getByText(fill("wiredHooksNone", AT))).toBeTruthy();
    expect(switchOf("Hooks for Claude Code").getAttribute("aria-checked")).toBe("false");
  });

  it("turns the hooks off from their switch", async () => {
    const one = claude();
    const on = drawn([one]);
    await open();
    await userEvent.click(switchOf("Hooks for Claude Code"));
    expect(on.onHook).toHaveBeenCalledTimes(1);
    expect(on.onHook).toHaveBeenCalledWith(one, false);
  });

  it("only opens the confirmation when the hooks switch is turned on", async () => {
    const one = claude({}, { on: false });
    const on = drawn([one]);
    await open();
    await userEvent.click(switchOf("Hooks for Claude Code"));
    expect(screen.getByRole("region", { name: "Add Tisty's hooks to Claude Code" })).toBeTruthy();
    expect(on.onHook).not.toHaveBeenCalled();
    expect(switchOf("Hooks for Claude Code").getAttribute("aria-checked")).toBe("false");
  });

  it("turns the hooks on only when the confirmation is accepted, and goes back to the detail", async () => {
    const one = claude({}, { on: false });
    const on = drawn([one]);
    await open();
    await userEvent.click(switchOf("Hooks for Claude Code"));
    const asked = within(screen.getByRole("region", { name: "Add Tisty's hooks to Claude Code" }));
    await userEvent.click(asked.getByRole("button", { name: "Add them" }));
    expect(on.onHook).toHaveBeenCalledTimes(1);
    expect(on.onHook).toHaveBeenCalledWith(one, true);
    expect(screen.queryByRole("region", { name: "Add Tisty's hooks to Claude Code" })).toBeNull();
    expect(switchOf("Listening for Claude Code")).toBeTruthy();
  });

  it("calls nothing when the confirmation says not now, and keeps the detail open", async () => {
    const one = claude({}, { on: false });
    const on = drawn([one]);
    await open();
    await userEvent.click(switchOf("Hooks for Claude Code"));
    const asked = within(screen.getByRole("region", { name: "Add Tisty's hooks to Claude Code" }));
    await userEvent.click(asked.getByRole("button", { name: "Not now" }));
    expect(on.onHook).not.toHaveBeenCalled();
    expect(screen.queryByRole("region", { name: "Add Tisty's hooks to Claude Code" })).toBeNull();
    expect(switchOf("Hooks for Claude Code").getAttribute("aria-checked")).toBe("false");
  });

  it("shows the file and what the hooks do in the confirmation", async () => {
    drawn([claude({}, { on: false })]);
    await open();
    await userEvent.click(switchOf("Hooks for Claude Code"));
    const asked = within(screen.getByRole("region", { name: "Add Tisty's hooks to Claude Code" }));
    expect(asked.getByText(fill("hooksAsk", AT))).toBeTruthy();
    expect(asked.getByText(AT)).toBeTruthy();
    expect(asked.getByText(t("hooksAskPlugin"))).toBeTruthy();
    expect(asked.getByText(t("mendWrites"))).toBeTruthy();
  });

  it("adds no plugin line to the confirmation of an agent without a plugin", async () => {
    const one = wiredOne("cursor", {
      name: "Cursor",
      wired: true,
      hooks: { on: false, at: "/c/hooks.json" },
    });
    drawn([one]);
    await userEvent.click(screen.getByRole("button", { name: /^Cursor/ }));
    await userEvent.click(switchOf("Hooks for Cursor"));
    const asked = within(screen.getByRole("region", { name: "Add Tisty's hooks to Cursor" }));
    expect(asked.getByText(fill("hooksAsk", "/c/hooks.json"))).toBeTruthy();
    expect(asked.queryByText(t("hooksAskPlugin"))).toBeNull();
    expect(asked.queryByText(t("hooksAskExtension"))).toBeNull();
  });

  it("speaks the confirmation in Spanish", async () => {
    adopt("es");
    const one = claude({}, { on: false });
    const on = drawn([one]);
    await userEvent.click(screen.getByRole("button", { name: /^Claude Code/ }));
    await userEvent.click(screen.getByRole("switch", { name: /^Hooks/ }));
    const asked = within(
      screen.getByRole("region", { name: "Poner los hooks de Tisty en Claude Code" }),
    );
    await userEvent.click(asked.getByRole("button", { name: "Ponerlos" }));
    expect(on.onHook).toHaveBeenCalledWith(one, true);
  });

  it("has no hooks switch for hooks the plugin brings, set up apart, unread or broken", async () => {
    const cases: Partial<NonNullable<Wired["hooks"]>>[] = [
      { on: false, plugged: true },
      { on: false, apart: true },
      { unread: true },
      { stray: [{ said: "/other/tisty", gone: false }] },
    ];
    for (const hooks of cases) {
      const view = render(
        <Rows all={[claude({}, hooks)]} held={false} paused={false} {...handlers()} />,
      );
      await userEvent.click(screen.getByRole("button", { name: /^Claude Code/ }));
      expect(screen.queryByRole("switch", { name: "Hooks for Claude Code" })).toBeNull();
      expect(screen.getByRole("switch", { name: "Listening for Claude Code" })).toBeTruthy();
      view.unmount();
    }
  });

  it("disables both switches while the door holds the work", async () => {
    drawn([claude()], { held: true });
    await open();
    expect(switchOf("Hooks for Claude Code").disabled).toBe(true);
    expect(switchOf("Listening for Claude Code").disabled).toBe(true);
  });

  it("asks before it stops listening, with what that does, and its yes disconnects", async () => {
    const one = claude();
    const on = drawn([one]);
    await open();
    await userEvent.click(switchOf("Listening for Claude Code"));
    const asked = within(screen.getByRole("region", { name: "Remove Tisty from Claude Code" }));
    expect(asked.getByText(fill("wiredListenOut", "Claude Code"))).toBeTruthy();
    expect(on.onJoin).not.toHaveBeenCalled();
    await userEvent.click(asked.getByRole("button", { name: "Yes, remove" }));
    expect(on.onJoin).toHaveBeenCalledTimes(1);
    expect(on.onJoin.mock.calls[0][0]).toBe(one);
  });

  it("goes back to the detail with Not now and sends nothing", async () => {
    const on = drawn([claude()]);
    await open();
    await userEvent.click(switchOf("Listening for Claude Code"));
    await userEvent.click(screen.getByRole("button", { name: "Not now" }));
    expect(screen.queryByRole("region")).toBeNull();
    expect(screen.getAllByRole("switch")).toHaveLength(2);
    expect(on.onJoin).not.toHaveBeenCalled();
  });

  it("shows the plugin as who brings Claude Code's hooks", async () => {
    await state(claude({}, { on: false, plugged: true }));
    expect(screen.getByText(t("hooksPlugged"))).toBeTruthy();
    expect(screen.getByText(t("wiredHooksBrought"))).toBeTruthy();
  });

  it("shows the extension as who brings Gemini's hooks", async () => {
    await state(gemini({ plugged: true }));
    expect(screen.getByText(t("hooksPluggedExtension"))).toBeTruthy();
    expect(screen.getByText(t("wiredHooksBroughtExtension"))).toBeTruthy();
  });

  it("shows hooks set up apart as the person's own way", async () => {
    await state(claude({}, { on: false, apart: true }));
    expect(screen.getByText(t("hooksOwnWay"))).toBeTruthy();
    expect(screen.getByText(t("hooksOwnWayWhy"))).toBeTruthy();
  });

  it("shows hooks that could not be read as such", async () => {
    await state(claude({}, { unread: true }));
    expect(screen.getByText(t("hooksUnread"))).toBeTruthy();
    expect(screen.getAllByText(fill("wiringUnread", AT)).length).toBeGreaterThan(0);
  });

  it("shows hooks pointing at another Tisty in amber", async () => {
    await state(claude({}, { stray: [{ said: "/other/tisty", gone: false }] }));
    const pill = screen.getByText(t("hooksAstray"));
    expect(pill.className).toContain("text-hue-amber");
  });

  it("shows the skills part with its saying and Change, and no pill", async () => {
    await state(claude(), { skills: skillsFor({ on: true, landing }) });
    expect(screen.getByText("Skills", { selector: "span" })).toBeTruthy();
    expect(screen.getByText(t("wiredSkillsAllOn"))).toBeTruthy();
    expect(screen.getByText("To bring up to date")).toBeTruthy();
    expect(screen.getByRole("button", { name: /^Change/ })).toBeTruthy();
    expect(screen.queryByText("Up to date")).toBeNull();
  });

  it("has no skills part without skills to read or on a WSL row", async () => {
    await state(claude({ place: "Ubuntu" }), { skills: skillsFor({ on: true, landing }) });
    expect(screen.queryByText("Skills", { selector: "span" })).toBeNull();
  });
});

describe("Update", () => {
  it("appears when the newest hooks are missing, and says so in amber", () => {
    drawn([claude({}, { lacksBefore: true })]);
    expect(screen.getByRole("button", { name: "Update" })).toBeTruthy();
    expect(screen.getByText(t("hooksMissOne")).className).toContain("text-hue-amber");
  });

  it("does not appear with nothing missing, hooks off, the plugin or the person's own way", () => {
    for (const one of [
      claude(),
      claude({}, { on: false, lacksBefore: true }),
      claude({}, { on: false, plugged: true, lacksBefore: true }),
      claude({}, { lacksBefore: true, apart: true }),
      claude({ wired: false }, { lacksBefore: true }),
    ]) {
      const view = render(<Rows all={[one]} held={false} paused={false} {...handlers()} />);
      expect(screen.queryByRole("button", { name: "Update" })).toBeNull();
      view.unmount();
    }
  });

  it("asks first, writes nothing before the yes, and sends only the hooks", async () => {
    const one = claude({}, { lacksBefore: true });
    const on = drawn([one]);
    await userEvent.click(screen.getByRole("button", { name: "Update" }));
    const asked = within(screen.getByRole("region", { name: "Update the hooks of Claude Code" }));
    expect(asked.getByText(AT)).toBeTruthy();
    expect(on.onComplete).not.toHaveBeenCalled();
    await userEvent.click(asked.getByRole("button", { name: "Update" }));
    expect(on.onComplete).toHaveBeenCalledTimes(1);
    expect(on.onComplete.mock.calls[0]).toEqual([one, { hooks: true, skills: false }]);
  });

  it("closes with Not now and sends nothing", async () => {
    const on = drawn([claude({}, { lacksBefore: true })]);
    await userEvent.click(screen.getByRole("button", { name: "Update" }));
    await userEvent.click(screen.getByRole("button", { name: "Not now" }));
    expect(screen.queryByRole("region")).toBeNull();
    expect(on.onComplete).not.toHaveBeenCalled();
  });

  it("says it in Spanish", () => {
    adopt("es");
    drawn([claude({}, { lacksBefore: true })]);
    expect(screen.getByRole("button", { name: "Actualizar" })).toBeTruthy();
  });
});

describe("hooks left over", () => {
  it("takes Tisty's own out when the plugin runs them too", async () => {
    const one = claude({}, { on: true, plugged: true });
    const on = drawn([one]);
    expect(screen.getByText(t("hooksTwice"))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "Remove them" }));
    expect(on.onHook).toHaveBeenCalledWith(one, false);
  });

  it("offers to remove the hooks of a row that is not connected", async () => {
    const one = wiredOne("cursor", { name: "Cursor", hooks: { on: true, at: "/c/hooks.json" } });
    const on = drawn([one]);
    expect(screen.getByText(fill("wiredLeftHooks", "/c/hooks.json"))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "Remove them" }));
    expect(on.onHook).toHaveBeenCalledWith(one, false);
  });

  it("says the hooks left behind in amber", () => {
    const one = wiredOne("cursor", { name: "Cursor", hooks: { on: true, at: "/c/hooks.json" } });
    drawn([one]);
    expect(screen.getByText(fill("wiredLeftHooks", "/c/hooks.json")).className).toContain(
      "text-hue-amber",
    );
    expect(screen.getByText(fill("wiredLeftHooks", "/c/hooks.json")).className).not.toContain(
      "text-soft",
    );
  });

  it("offers nothing to take out of a row that is joined with its own hooks", () => {
    drawn([claude()]);
    expect(screen.queryByRole("button", { name: "Remove them" })).toBeNull();
  });

  it("says Codex's hooks wait for approval until they ran, in amber, and no other agent's", () => {
    const codex = (hooks: Partial<NonNullable<Wired["hooks"]>> = {}) =>
      wiredOne("codex", { wired: true, hooks: { on: true, at: "/c.json", ...hooks } });
    const waiting = render(<Rows all={[codex()]} held={false} paused={false} {...handlers()} />);
    expect(screen.getByText(t("hooksCodexTrust")).className).toContain("text-hue-amber");
    waiting.unmount();
    const ran = render(
      <Rows all={[codex({ ran: RAN })]} held={false} paused={false} {...handlers()} />,
    );
    expect(screen.queryByText(t("hooksCodexTrust"))).toBeNull();
    ran.unmount();
    const plugin = render(
      <Rows
        all={[codex({ on: false, plugged: true })]}
        held={false}
        paused={false}
        {...handlers()}
      />,
    );
    expect(screen.queryByText(t("hooksCodexTrust"))).toBeNull();
    plugin.unmount();
    drawn([claude()]);
    expect(screen.queryByText(t("hooksCodexTrust"))).toBeNull();
  });

  it("says the newest hooks are missing", () => {
    drawn([claude({}, { lacksBefore: true })]);
    expect(screen.getByText(t("hooksMissOne"))).toBeTruthy();
  });
});

describe("joining from a row", () => {
  const skills: TistySkills = skillsFor({ on: false, landing });
  const bare = { on: false, at: AT };
  const cursor = () => wiredOne("claude-code", { name: "Claude Code", hooks: bare, wired: false });

  it("asks with one yes that gives the listening, the skills and the hooks", async () => {
    const on = drawn([cursor()], { skills });
    await userEvent.click(screen.getByRole("button", { name: "Connect to Tisty" }));
    const asked = within(screen.getByRole("region", { name: "Connect Claude Code to Tisty" }));
    expect(asked.getByText(fill("joinGives", "Claude Code"))).toBeTruthy();
    expect(asked.getByText(t("joinGivesSkills"))).toBeTruthy();
    expect(asked.getByText(t("joinGivesHooks"))).toBeTruthy();
    expect(asked.queryByRole("checkbox")).toBeNull();

    await userEvent.click(asked.getByRole("button", { name: "Connect" }));

    expect(on.onJoin).toHaveBeenCalledTimes(1);
    expect(on.onJoin.mock.calls[0][1]).toEqual({ hooks: true, skills: true });
  });

  it("lets the person choose by parts and untick them", async () => {
    const on = drawn([cursor()], { skills });
    await userEvent.click(screen.getByRole("button", { name: "Connect to Tisty" }));
    const asked = within(screen.getByRole("region", { name: "Connect Claude Code to Tisty" }));
    expect(asked.queryByRole("checkbox")).toBeNull();
    await userEvent.click(asked.getByRole("button", { name: "Choose by parts" }));
    const ticks = asked.getAllByRole("checkbox");
    expect(ticks).toHaveLength(2);
    await userEvent.click(ticks[0]);
    await userEvent.click(asked.getByRole("button", { name: "Connect" }));

    expect(on.onJoin.mock.calls[0][1]).toEqual({ hooks: false, skills: true });
  });

  it("lets the person untick both and connect only the listening", async () => {
    const on = drawn([cursor()], { skills });
    await userEvent.click(screen.getByRole("button", { name: "Connect to Tisty" }));
    const asked = within(screen.getByRole("region", { name: "Connect Claude Code to Tisty" }));
    await userEvent.click(asked.getByRole("button", { name: "Choose by parts" }));
    for (const tick of asked.getAllByRole("checkbox")) await userEvent.click(tick);
    await userEvent.click(asked.getByRole("button", { name: "Connect" }));

    expect(on.onJoin.mock.calls[0][1]).toEqual({ hooks: false, skills: false });
  });

  it("connects at once when there are no parts to add", async () => {
    const on = drawn([wiredOne("codex", { name: "Codex" })]);
    await userEvent.click(screen.getByRole("button", { name: "Connect to Tisty" }));
    expect(screen.queryByRole("region")).toBeNull();
    expect(on.onJoin).toHaveBeenCalledTimes(1);
  });

  it("offers no choice by parts when there is nothing to choose", async () => {
    drawn([wiredOne("cursor", { name: "Cursor", hooks: { on: true, at: "/c.json" } })]);
    await userEvent.click(screen.getByRole("button", { name: "Connect to Tisty" }));
    expect(screen.queryByRole("button", { name: "Choose by parts" })).toBeNull();
  });
});

describe("connecting a row that is not connected yet", () => {
  it("asks first on Claude Code, tells the plugin records are read, and wires on Connect", async () => {
    const on = drawn([wiredOne("claude-code", { name: "Claude Code" })]);

    await userEvent.click(screen.getByRole("button", { name: t("wiringJoin") }));

    expect(on.onJoin).not.toHaveBeenCalled();
    expect(screen.getByText(t("hooksAskPlugin"))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t("joinYes") }));
    expect(on.onJoin).toHaveBeenCalledTimes(1);
    expect(on.onJoin.mock.calls[0][0].id).toBe("claude-code");
  });

  it("asks first on Gemini CLI and tells its extensions are read", async () => {
    const on = drawn([wiredOne("gemini-cli", { name: "Gemini CLI" })]);

    await userEvent.click(screen.getByRole("button", { name: t("wiringJoin") }));

    expect(on.onJoin).not.toHaveBeenCalled();
    expect(screen.getByText(t("hooksAskExtension"))).toBeTruthy();
  });

  it("connects at once an agent with no plugin or extension and nothing to ask", async () => {
    const on = drawn([wiredOne("cursor", { name: "Cursor" })]);

    await userEvent.click(screen.getByRole("button", { name: t("wiringJoin") }));

    expect(on.onJoin).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("button", { name: t("joinYes") })).toBeNull();
  });
});

describe("a Claude Code row the Tisty plugin connects", () => {
  const plugged = (more: Partial<Wired> = {}) =>
    claude({ wired: false, byPlugin: true, ...more }, { on: false, plugged: true });

  it("is a joined row with no Connect, Disconnect or Update, and no warning", () => {
    drawn([plugged()], { skills: skillsFor({ on: true, landing }) });

    expect(screen.getByRole("button", { name: /^Claude Code/ }).getAttribute("aria-expanded")).toBe(
      "false",
    );
    expect(screen.queryByRole("button", { name: t("wiringJoin") })).toBeNull();
    expect(screen.queryByRole("button", { name: t("wiringOut") })).toBeNull();
    expect(screen.queryByRole("button", { name: t("wiredUpdate") })).toBeNull();
    expect(screen.queryByText(/two Tisty servers/)).toBeNull();
  });

  it("lets the person stop reading the plugin from its detail", async () => {
    const on = drawn([plugged()]);

    await open();
    expect(screen.getByText(t("wiredListenPlugin"))).toBeTruthy();
    expect(screen.queryByRole("switch", { name: "Listening for Claude Code" })).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: t("wiredForget") }));

    expect(on.onForget).toHaveBeenCalledTimes(1);
    expect(on.onForget.mock.calls[0][0].id).toBe("claude-code");
  });

  it("warns of two servers when Tisty also wrote its own, and removes its entry on request", async () => {
    const on = drawn([claude({ wired: true, byPlugin: true })]);

    expect(
      screen.getByText(fill("wiredTwoServers", "/home/someone/claude-code.json")),
    ).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t("wiredLeave") }));

    expect(on.onLeave).toHaveBeenCalledTimes(1);
    expect(on.onLeave.mock.calls[0][0].id).toBe("claude-code");
    expect(on.onJoin).not.toHaveBeenCalled();
  });

  it("marks a row with two servers with the amber dot", () => {
    const view = render(
      <Rows
        all={[claude({ wired: true, byPlugin: true })]}
        held={false}
        paused={false}
        {...handlers()}
      />,
    );
    expect(view.container.querySelector("span.bg-hue-amber")).not.toBeNull();
  });

  it("names the file and says it goes back to how it was in the two-servers line", () => {
    drawn([claude({ wired: true, byPlugin: true, at: "/home/someone/.claude.json" })]);

    const line = screen.getByText(/two Tisty servers/);
    expect(line.textContent).toContain("/home/someone/.claude.json");
    expect(line.textContent).toContain("how it was before Tisty");
    expect(line.textContent).not.toContain(".before-tisty");
    expect(line.textContent).not.toContain("{name}");
  });

  it("does not offer the stop-reading button on a row Tisty connected itself", async () => {
    drawn([claude()]);

    await open();

    expect(screen.queryByRole("button", { name: t("wiredForget") })).toBeNull();
    expect(screen.queryByText(/two Tisty servers/)).toBeNull();
  });
});

describe("the row of a Copilot home reached through a link", () => {
  const home = (linked: "sharesUsual" | "away", more: Partial<Wired> = {}) =>
    wiredOne("copilot@work", {
      name: "GitHub Copilot CLI · ~/.copilot-work",
      at: "/home/someone/.copilot-work/mcp-config.json",
      wired: true,
      astray: true,
      hooks: { on: true, at: "/home/someone/.copilot-work/hooks/tisty.json", lacksBefore: true },
      linked,
      ...more,
    });

  it("shows its name, why Tisty leaves it, and its file, with nothing to press", () => {
    drawn([home("sharesUsual")]);
    expect(screen.getByText("GitHub Copilot CLI · ~/.copilot-work")).toBeTruthy();
    expect(screen.getByText(t("wiringCopilotShares"))).toBeTruthy();
    expect(screen.getByText("/home/someone/.copilot-work/mcp-config.json")).toBeTruthy();
    expect(screen.queryAllByRole("button")).toHaveLength(0);
    expect(screen.queryByRole("switch")).toBeNull();
  });

  it("says it reaches its files away from the user folder for the other link", () => {
    drawn([home("away")]);
    expect(screen.getByText(t("wiringCopilotAway"))).toBeTruthy();
    expect(screen.queryByText(t("wiringCopilotShares"))).toBeNull();
  });

  it("never asks to join, fix or complete it, whatever it holds", () => {
    const on = drawn([home("away", { wired: false, astray: false })]);
    expect(screen.queryByText("Fix")).toBeNull();
    expect(on.onJoin).not.toHaveBeenCalled();
    expect(on.onFix).not.toHaveBeenCalled();
    expect(on.onComplete).not.toHaveBeenCalled();
  });

  it("leaves an ordinary Copilot home as a row of its own", () => {
    drawn([home("away", { linked: null, astray: false })]);
    expect(screen.queryByText(t("wiringCopilotAway"))).toBeNull();
    expect(screen.getAllByRole("button").length).toBeGreaterThan(0);
  });
});
