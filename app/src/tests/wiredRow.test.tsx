import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { hooksToken, offeredHere, SKILLS_DECLINED } from "../agentsOffered";
import type { TistySkills } from "../agentsSync";
import type { Wired } from "../core";
import { adopt, fill, t } from "../locales";
import Rows, { missing, partsLine, type RowProps } from "../ui/WiredRow";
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

const detail = () => userEvent.click(screen.getByRole("button", { name: "Detail" }));

beforeEach(() => {
  adopt("en");
  window.localStorage.clear();
  offeredHere.put([]);
});

describe("the parts line of a joined row", () => {
  it("lists listening, skills and hooks from what is really there", () => {
    const skills = skillsFor({ on: true, landing });
    drawn([claude()], { skills });
    expect(screen.getByText(/^Listening, skills and hooks/)).toBeTruthy();
  });

  it("leaves out the skills that are not on, and the hooks that are not running", () => {
    drawn([claude({}, { on: false })], { skills: skillsFor({ on: false, landing }) });
    expect(screen.getByText(/^Listening$/)).toBeTruthy();
  });

  it("counts the skills the plugin brings, and the hooks the plugin brings", () => {
    const skills = skillsFor({ on: false, plugged: ["claude"], landing });
    drawn([claude({}, { on: false, plugged: true })], { skills });
    expect(screen.getByText(/^Listening, skills and hooks/)).toBeTruthy();
  });

  it("names only listening and hooks without skills", () => {
    drawn([claude()]);
    expect(screen.getByText(/^Listening and hooks/)).toBeTruthy();
  });

  it("does not count hooks that could not be read", () => {
    drawn([claude({}, { on: true, unread: true })]);
    expect(screen.getByText(/^Listening$/)).toBeTruthy();
  });

  it("builds it with partsLine", () => {
    expect(partsLine(claude(), skillsFor({ on: true, landing }))).toBe(
      "Listening, skills and hooks",
    );
    expect(partsLine(claude({}, { on: false }), null)).toBe("Listening");
    adopt("es");
    expect(partsLine(claude(), skillsFor({ on: true, landing }))).toBe("Escucha, skills y hooks");
  });
});

describe("the last use of the hooks", () => {
  it("says when they last ran", () => {
    drawn([claude({}, { ran: RAN })]);
    expect(screen.getByText(/^Last used: /)).toBeTruthy();
    expect(screen.queryByText("Never ran")).toBeNull();
  });

  it("says in amber that they never ran when there is no stamp", () => {
    drawn([claude()]);
    const never = screen.getByText("Never ran");
    expect(never.className).toContain("text-hue-amber");
  });

  it("says the hooks are paused in Door instead of the last use", () => {
    drawn([claude({}, { ran: RAN })], { paused: true });
    expect(screen.getByText("Hooks paused in Door")).toBeTruthy();
    expect(screen.queryByText(/Last used/)).toBeNull();
    expect(screen.queryByText("Never ran")).toBeNull();
  });

  it("says nothing of the last use for an agent in WSL", () => {
    drawn([claude({ place: "Ubuntu", id: "wsl:Ubuntu:claude-code" }, { ran: RAN })]);
    expect(screen.queryByText(/Last used/)).toBeNull();
    expect(screen.queryByText("Never ran")).toBeNull();
    expect(screen.getByText(/^Listening and hooks/)).toBeTruthy();
  });

  it("says nothing of it when no hooks run", () => {
    drawn([claude({}, { on: false })]);
    expect(screen.queryByText("Never ran")).toBeNull();
    expect(screen.queryByText(/Last used/)).toBeNull();
  });

  it("says it in Spanish", () => {
    adopt("es");
    const { unmount } = render(
      <Rows all={[claude({}, { ran: RAN })]} held={false} paused={false} {...handlers()} />,
    );
    expect(screen.getByText(/^Último uso: /)).toBeTruthy();
    unmount();
    render(<Rows all={[claude()]} held={false} paused={false} {...handlers()} />);
    expect(screen.getByText("Nunca corrió")).toBeTruthy();
  });
});

describe("the row chrome", () => {
  it("shows Connected to Tisty, Disconnect and Detail on a joined row", () => {
    drawn([claude()]);
    expect(screen.getByText("Connected to Tisty")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Disconnect" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Detail" })).toBeTruthy();
    expect(screen.queryByRole("switch")).toBeNull();
    expect(screen.queryByRole("button", { name: "Connect to Tisty" })).toBeNull();
  });

  it("keeps Connect to Tisty and By hand on one that is not joined", () => {
    drawn([wiredOne("cursor", { name: "Cursor" })]);
    expect(screen.getByRole("button", { name: "Connect to Tisty" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "How to connect it by hand" }).textContent).toBe(
      "By hand",
    );
    expect(screen.queryByRole("button", { name: "Detail" })).toBeNull();
  });

  it("shows the file an unjoined row reads, and not a joined one", () => {
    drawn([wiredOne("cursor", { name: "Cursor" }), claude()]);
    expect(screen.getByText("/home/someone/cursor.json")).toBeTruthy();
    expect(screen.queryByText("/home/someone/claude-code.json")).toBeNull();
  });

  it("disconnects after asking", async () => {
    const on = drawn([claude()]);
    await userEvent.click(screen.getByRole("button", { name: "Disconnect" }));
    expect(on.onJoin).not.toHaveBeenCalled();
    await userEvent.click(screen.getByRole("button", { name: "Yes, remove" }));
    expect(on.onJoin).toHaveBeenCalledTimes(1);
  });
});

describe("Complete", () => {
  const skills = skillsFor({ on: false, landing });

  it("appears when the hooks are missing", () => {
    drawn([claude({}, { on: false })]);
    expect(screen.getByRole("button", { name: "Complete" })).toBeTruthy();
  });

  it("appears when the skills are missing", () => {
    drawn([claude()], { skills });
    expect(screen.getByRole("button", { name: "Complete" })).toBeTruthy();
  });

  it("does not appear when nothing is missing", () => {
    drawn([claude()], { skills: skillsFor({ on: true, landing }) });
    expect(screen.queryByRole("button", { name: "Complete" })).toBeNull();
  });

  it("does not appear on a row that is not joined", () => {
    drawn([claude({ wired: false }, { on: false })], { skills });
    expect(screen.queryByRole("button", { name: "Complete" })).toBeNull();
  });

  it("does not appear when the plugin brings the hooks and the skills", () => {
    drawn([claude({}, { on: false, plugged: true })], {
      skills: skillsFor({ plugged: ["claude"], landing }),
    });
    expect(screen.queryByRole("button", { name: "Complete" })).toBeNull();
  });

  it("does not offer the hooks again once the person left them out", () => {
    offeredHere.put([hooksToken("claude-code")]);
    expect(missing(claude({}, { on: false }), null)).toEqual({ hooks: false, skills: false });
    drawn([claude({}, { on: false })]);
    expect(screen.queryByRole("button", { name: "Complete" })).toBeNull();
  });

  it("offers the newest hooks again even then", () => {
    offeredHere.put([hooksToken("claude-code")]);
    expect(missing(claude({}, { lacksBefore: true }), null).hooks).toBe(true);
  });

  it("does not offer the skills again once they were turned off", () => {
    offeredHere.put([SKILLS_DECLINED]);
    expect(missing(claude(), skills)).toEqual({ hooks: false, skills: false });
    expect(missing(claude(), skillsFor({ landing }))).toEqual({ hooks: false, skills: false });
  });

  it("offers neither the skills of a WSL row", () => {
    expect(missing(claude({ place: "Ubuntu" }), skills).skills).toBe(false);
  });

  it("asks first with only what is missing, and writes nothing before the yes", async () => {
    const on = drawn([claude()], { skills });
    await userEvent.click(screen.getByRole("button", { name: "Complete" }));
    const asked = within(screen.getByRole("region", { name: "Complete Claude Code" }));
    expect(asked.getByText("/h/.claude/skills")).toBeTruthy();
    expect(asked.queryByText(AT)).toBeNull();
    expect(on.onComplete).not.toHaveBeenCalled();

    await userEvent.click(asked.getByRole("button", { name: "Complete" }));

    expect(on.onComplete).toHaveBeenCalledTimes(1);
    expect(on.onComplete.mock.calls[0][1]).toEqual({ hooks: false, skills: true });
  });

  it("sends the hooks when they are what is missing", async () => {
    const on = drawn([claude({}, { on: false })]);
    await userEvent.click(screen.getByRole("button", { name: "Complete" }));
    const asked = within(screen.getByRole("region", { name: "Complete Claude Code" }));
    expect(asked.getByText(AT)).toBeTruthy();
    await userEvent.click(asked.getByRole("button", { name: "Complete" }));
    expect(on.onComplete.mock.calls[0][1]).toEqual({ hooks: true, skills: false });
  });

  it("sends both when both are missing", async () => {
    const on = drawn([claude({}, { on: false })], { skills });
    await userEvent.click(screen.getByRole("button", { name: "Complete" }));
    const asked = within(screen.getByRole("region", { name: "Complete Claude Code" }));
    await userEvent.click(asked.getByRole("button", { name: "Complete" }));
    expect(on.onComplete.mock.calls[0][1]).toEqual({ hooks: true, skills: true });
  });

  it("closes with Not now and sends nothing", async () => {
    const on = drawn([claude({}, { on: false })]);
    await userEvent.click(screen.getByRole("button", { name: "Complete" }));
    await userEvent.click(screen.getByRole("button", { name: "Not now" }));
    expect(screen.queryByRole("region")).toBeNull();
    expect(on.onComplete).not.toHaveBeenCalled();
  });

  it("says it in Spanish", () => {
    adopt("es");
    drawn([claude({}, { on: false })]);
    expect(screen.getByRole("button", { name: "Completar" })).toBeTruthy();
  });
});

describe("Detail", () => {
  const state = async (one: Wired, more: More = {}) => {
    drawn([one], more);
    await detail();
  };

  it("lists listening, hooks and skills as parts with their pills", async () => {
    const synced = landing.map((one) => ({ ...one, standing: "upToDate" }));
    await state(claude({}, { ran: RAN }), { skills: skillsFor({ on: true, landing: synced }) });
    expect(screen.getByText("Connected", { selector: "span" })).toBeTruthy();
    expect(screen.getByText("Hooks", { selector: "span" })).toBeTruthy();
    expect(screen.getByText("On", { selector: "span" })).toBeTruthy();
    expect(screen.getByText("Skills", { selector: "span" })).toBeTruthy();
    expect(screen.getByText("Up to date")).toBeTruthy();
    expect(screen.getByText(t("wiredDetailFoot"))).toBeTruthy();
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
    await detail();
    expect(screen.getByText("27 filed")).toBeTruthy();
  });

  it("shows Tisty's own hooks as On with where it wrote them", async () => {
    await state(claude());
    expect(screen.getByText(fill("wiredHooksMine", AT))).toBeTruthy();
    expect(screen.getByText("On", { selector: "span" })).toBeTruthy();
  });

  it("shows the hooks as Paused when Door has them paused", async () => {
    await state(claude(), { paused: true });
    expect(screen.getByText("Paused")).toBeTruthy();
  });

  it("shows the hooks Tisty has not added", async () => {
    await state(claude({}, { on: false }));
    expect(screen.getByText("Not added")).toBeTruthy();
    expect(screen.getByText(fill("wiredHooksNone", AT))).toBeTruthy();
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

  it("shows a skills pill that says it is behind", async () => {
    await state(claude(), {
      skills: skillsFor({ on: true, landing }),
      onSkills: vi.fn(),
    });
    expect(screen.getByText("To bring up to date")).toBeTruthy();
  });

  it("has no skills part without skills to read or on a WSL row", async () => {
    await state(claude({ place: "Ubuntu" }), { skills: skillsFor({ on: true, landing }) });
    expect(screen.queryByText("Skills", { selector: "span" })).toBeNull();
  });

  it("closes when pressed again", async () => {
    await state(claude());
    await detail();
    expect(screen.queryByText(t("wiredDetailFoot"))).toBeNull();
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

  it("offers nothing to take out of a row that is joined with its own hooks", () => {
    drawn([claude()]);
    expect(screen.queryByRole("button", { name: "Remove them" })).toBeNull();
  });

  it("says Codex's hooks are approved by hand, and no other agent's", () => {
    const { unmount } = render(
      <Rows
        all={[wiredOne("codex", { wired: true, hooks: { on: true, at: "/c.json" } })]}
        held={false}
        paused={false}
        {...handlers()}
      />,
    );
    expect(screen.getByText(t("hooksCodexTrust"))).toBeTruthy();
    unmount();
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

  it("says it is connected to Tisty and offers no Connect, Disconnect or Complete", () => {
    drawn([plugged()], { skills: skillsFor({ on: true, landing }) });

    expect(screen.getByText(t("wiringOn"))).toBeTruthy();
    expect(screen.queryByRole("button", { name: t("wiringJoin") })).toBeNull();
    expect(screen.queryByRole("button", { name: t("wiringOut") })).toBeNull();
    expect(screen.queryByRole("button", { name: t("wiredComplete") })).toBeNull();
    expect(screen.queryByText(/two Tisty servers/)).toBeNull();
  });

  it("lets the person stop reading the plugin from its detail", async () => {
    const on = drawn([plugged()]);

    await detail();
    expect(screen.getByText(t("wiredListenPlugin"))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t("wiredForget") }));

    expect(on.onForget).toHaveBeenCalledTimes(1);
    expect(on.onForget.mock.calls[0][0].id).toBe("claude-code");
  });

  it("asks nothing more of a row the plugin connects", () => {
    expect(missing(plugged(), skillsFor({ on: false, landing }))).toEqual({
      hooks: false,
      skills: false,
    });
  });

  it("warns of two servers when Tisty also wrote its own, and removes its entry on request", async () => {
    const on = drawn([claude({ wired: true, byPlugin: true })]);

    expect(
      screen.getByText(fill("wiredTwoServers", "/home/someone/claude-code.json")),
    ).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t("wiredLeave") }));

    expect(on.onLeave).toHaveBeenCalledTimes(1);
    expect(on.onLeave.mock.calls[0][0].id).toBe("claude-code");
    expect(screen.getByRole("button", { name: t("wiringOut") })).toBeTruthy();
  });

  it("names the file and the copy it keeps in the two-servers line", () => {
    drawn([claude({ wired: true, byPlugin: true, at: "/home/someone/.claude.json" })]);

    const line = screen.getByText(/two Tisty servers/);
    expect(line.textContent).toContain("/home/someone/.claude.json");
    expect(line.textContent).toContain(".before-tisty-last");
    expect(line.textContent).not.toContain("{name}");
  });

  it("does not offer the stop-reading button on a row Tisty connected itself", async () => {
    drawn([claude()]);

    await detail();

    expect(screen.queryByRole("button", { name: t("wiredForget") })).toBeNull();
    expect(screen.queryByText(/two Tisty servers/)).toBeNull();
  });
});
