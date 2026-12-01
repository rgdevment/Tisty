import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { partsIn } from "../agentsAmiss";
import { addExtras, mendOne } from "../agentsMending";
import type { Agent, Wired } from "../core";
import { adopt, fill, t } from "../locales";
import { ownOf } from "../tistyOwn";
import { HooksNotes, HooksPart } from "../ui/Hooking";
import MendAsk, { ExtrasTicks, HooksAsk, JoinAsk, PluginSaid } from "../ui/MendAsk";
import { TistyOwnCard } from "../ui/TistyOwn";
import { knownFor, lostOne, skillsFor, strayHooks, wiredOne } from "./knownFor";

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

const CLAUDE_AT = "/home/someone/.claude/settings.json";
const GEMINI_AT = "/home/someone/.gemini/settings.json";

const claude = (hooks: Partial<NonNullable<Wired["hooks"]>> = {}) =>
  wiredOne("claude-code", {
    name: "Claude Code",
    wired: true,
    hooks: { on: false, at: CLAUDE_AT, ...hooks },
  });

const gemini = (hooks: Partial<NonNullable<Wired["hooks"]>> = {}) =>
  wiredOne("gemini-cli", {
    name: "Gemini CLI",
    wired: true,
    hooks: { on: false, at: GEMINI_AT, ...hooks },
  });

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
  ipc.answer = () => Promise.resolve(null);
});

const hooking = (one: Wired, onHook: (one: Wired, on: boolean) => void = () => {}) =>
  render(
    <>
      <ul>
        <HooksPart one={one} paused={false} held={false} onHook={onHook} />
      </ul>
      <HooksNotes one={one} held={false} onHook={onHook} />
    </>,
  );

describe("the hooks row says who brings the hooks", () => {
  it.each([
    [claude({ plugged: true }), "hooksPlugged"],
    [gemini({ plugged: true }), "hooksPluggedExtension"],
  ] as const)("shows the pill of %#", (one, word) => {
    hooking(one);
    expect(screen.getByText(t(word))).toBeTruthy();
  });

  it("says in the detail who brings them", () => {
    const { unmount } = hooking(claude({ plugged: true }));
    expect(screen.getByText(t("wiredHooksBrought"))).toBeTruthy();
    unmount();
    hooking(gemini({ plugged: true }));
    expect(screen.getByText(t("wiredHooksBroughtExtension"))).toBeTruthy();
  });

  it("shows no pill when nothing brings them", () => {
    hooking(gemini());
    expect(screen.queryByText(t("hooksPluggedExtension"))).toBeNull();
    expect(screen.queryByText(t("hooksPlugged"))).toBeNull();
  });

  it("says hooks run twice with the plugin's word for Claude Code and the extension's for Gemini", () => {
    const { unmount } = hooking(claude({ plugged: true, on: true }));
    expect(screen.getByText(t("hooksTwice"))).toBeTruthy();
    expect(screen.queryByText(t("hooksTwiceExtension"))).toBeNull();
    unmount();

    hooking(gemini({ plugged: true, on: true }));
    expect(screen.getByText(t("hooksTwiceExtension"))).toBeTruthy();
    expect(screen.queryByText(t("hooksTwice"))).toBeNull();
  });

  it("offers to take Tisty's own out when they run twice", async () => {
    const onHook = vi.fn();
    const one = gemini({ plugged: true, on: true });
    hooking(one, onHook);
    await userEvent.click(screen.getByRole("button", { name: t("wiredHooksOut") }));
    expect(onHook).toHaveBeenCalledWith(one, false);
  });

  it("does not say twice when they are not on beside the extension's", () => {
    hooking(gemini({ plugged: true, on: false }));
    expect(screen.queryByText(t("hooksTwiceExtension"))).toBeNull();
    expect(screen.queryByRole("button", { name: t("wiredHooksOut") })).toBeNull();
  });

  it("offers no knob while the extension brings them and none is on", () => {
    hooking(gemini({ plugged: true }));
    expect(screen.queryByRole("switch")).toBeNull();
    expect(screen.queryByRole("button")).toBeNull();
  });

  it("tells before updating that Gemini's extensions are read, and Claude's plugin records", () => {
    const { unmount } = render(
      <HooksAsk one={gemini()} held={false} onYes={() => {}} onNo={() => {}} />,
    );
    expect(screen.getByText(t("hooksAskExtension"))).toBeTruthy();
    expect(screen.getByText(fill("hooksAsk", GEMINI_AT))).toBeTruthy();
    expect(screen.queryByText(t("hooksAskPlugin"))).toBeNull();
    unmount();

    render(<HooksAsk one={claude()} held={false} onYes={() => {}} onNo={() => {}} />);
    expect(screen.getByText(t("hooksAskPlugin"))).toBeTruthy();
    expect(screen.queryByText(t("hooksAskExtension"))).toBeNull();
  });

  it("shows what the hooks do, the file, and the add title and button when fresh", () => {
    const { unmount } = render(
      <HooksAsk one={claude()} fresh held={false} onYes={() => {}} onNo={() => {}} />,
    );
    const asked = within(
      screen.getByRole("region", { name: fill("wiredHooksAddTitle", "Claude Code") }),
    );
    expect(asked.getByText(fill("hooksAsk", CLAUDE_AT))).toBeTruthy();
    expect(asked.getByText(t("hooksAskPlugin"))).toBeTruthy();
    expect(asked.getByText(CLAUDE_AT)).toBeTruthy();
    expect(asked.getByRole("button", { name: t("wiredHooksAdd") })).toBeTruthy();
    expect(asked.queryByRole("button", { name: t("wiredUpdate") })).toBeNull();
    unmount();

    render(<HooksAsk one={claude()} held={false} onYes={() => {}} onNo={() => {}} />);
    const updating = within(
      screen.getByRole("region", { name: fill("wiredUpdateTitle", "Claude Code") }),
    );
    expect(updating.getByRole("button", { name: t("wiredUpdate") })).toBeTruthy();
    expect(updating.queryByRole("button", { name: t("wiredHooksAdd") })).toBeNull();
  });

  it("calls yes and no from the fresh confirmation", async () => {
    const onYes = vi.fn();
    const onNo = vi.fn();
    render(<HooksAsk one={gemini()} fresh held={false} onYes={onYes} onNo={onNo} />);
    await userEvent.click(screen.getByRole("button", { name: t("wiredHooksAdd") }));
    expect(onYes).toHaveBeenCalledTimes(1);
    await userEvent.click(screen.getByRole("button", { name: t("agentsNotNow") }));
    expect(onNo).toHaveBeenCalledTimes(1);
  });

  it("adds no line to an agent that has no plugin or extension", () => {
    const one = wiredOne("cursor", { name: "Cursor", hooks: { on: false, at: "/c.json" } });
    render(<HooksAsk one={one} held={false} onYes={() => {}} onNo={() => {}} />);
    expect(screen.getByText(fill("hooksAsk", "/c.json"))).toBeTruthy();
    expect(screen.queryByText(t("hooksAskPlugin"))).toBeNull();
    expect(screen.queryByText(t("hooksAskExtension"))).toBeNull();
  });

  it("says it in Spanish too", () => {
    adopt("es");
    const { unmount } = hooking(gemini({ plugged: true }));
    expect(screen.getByText(t("hooksPluggedExtension"))).toBeTruthy();
    unmount();
    hooking(gemini({ plugged: true, on: true }));
    expect(screen.getByText(t("hooksTwiceExtension"))).toBeTruthy();
  });
});

describe("the asks before a fix or a join", () => {
  const parts = { connection: undefined, hooks: ["/old/tisty"] };

  it("says before a fix what is read, or that hooks the extension brings are taken out", () => {
    const { unmount } = render(<PluginSaid one={gemini()} parts={parts} />);
    expect(screen.getByText(t("hooksAskExtension"))).toBeTruthy();
    unmount();

    const { unmount: again } = render(<PluginSaid one={gemini({ plugged: true })} parts={parts} />);
    expect(screen.getByText(t("mendHooksGoExtension"))).toBeTruthy();
    again();

    const { unmount: last } = render(<PluginSaid one={claude({ plugged: true })} parts={parts} />);
    expect(screen.getByText(t("mendHooksGo"))).toBeTruthy();
    last();

    const { container } = render(
      <PluginSaid one={wiredOne("cursor", { hooks: { on: true, at: "/c" } })} parts={parts} />,
    );
    expect(container.textContent).toBe("");
  });

  it("says nothing of the hooks when the fix names none", () => {
    const { container } = render(
      <PluginSaid one={gemini({ plugged: true })} parts={{ connection: "/x", hooks: [] }} />,
    );
    expect(container.textContent).toBe("");
  });

  it("puts the extension's line in the fix of a Gemini whose hooks the extension brings", () => {
    const one = lostOne("gemini-cli", {
      name: "Gemini CLI",
      hooks: { ...strayHooks(), plugged: true },
    });
    render(<MendAsk one={one} folders={[]} held={false} onYes={() => {}} onNo={() => {}} />);
    expect(screen.getByText(t("mendHooksGoExtension"))).toBeTruthy();
  });

  it("lists each ask line once in the ticks of the hooks, for Claude and Gemini together", () => {
    render(
      <ExtrasTicks
        hooks={[claude(), gemini(), gemini()]}
        skills={null}
        withHooks
        onHooks={() => {}}
        withSkills={false}
        onSkills={() => {}}
      />,
    );
    expect(screen.getAllByText(t("hooksAskPlugin"))).toHaveLength(1);
    expect(screen.getAllByText(t("hooksAskExtension"))).toHaveLength(1);
  });

  it("lists only Gemini's line in the ticks when only Gemini is there", () => {
    render(
      <ExtrasTicks
        hooks={[gemini()]}
        skills={null}
        withHooks
        onHooks={() => {}}
        withSkills={false}
        onSkills={() => {}}
      />,
    );
    expect(screen.getByText(t("hooksAskExtension"))).toBeTruthy();
    expect(screen.queryByText(t("hooksAskPlugin"))).toBeNull();
  });

  it("lists the lines of both in the join ask, also for an agent whose hooks are brought", () => {
    const { unmount } = render(
      <JoinAsk all={[claude(), gemini()]} held={false} onYes={() => {}} onNo={() => {}} />,
    );
    expect(screen.getByText(t("hooksAskPlugin"))).toBeTruthy();
    expect(screen.getByText(t("hooksAskExtension"))).toBeTruthy();
    unmount();

    render(
      <JoinAsk
        all={[claude(), gemini({ plugged: true })]}
        held={false}
        onYes={() => {}}
        onNo={() => {}}
      />,
    );
    expect(screen.getByText(t("hooksAskPlugin"))).toBeTruthy();
    expect(screen.getByText(t("hooksAskExtension"))).toBeTruthy();
  });
});

const door: Agent = { on: true, called: "espino 3" };

const ownCard = (agents: Wired[]) => {
  const skills = skillsFor({ on: true });
  render(
    <TistyOwnCard
      own={ownOf({ agent: door, agents, skills })}
      skills={skills}
      known={knownFor({ agent: door, agents })}
      onHooks={vi.fn()}
      onClose={vi.fn()}
    />,
  );
};

describe("the card of Tisty's own parts", () => {
  it("only summarises: it asks nothing about what it reads for Claude or Gemini", () => {
    ownCard([claude(), gemini()]);
    expect(screen.queryByText(t("hooksAskPlugin"))).toBeNull();
    expect(screen.queryByText(t("hooksAskExtension"))).toBeNull();
    expect(screen.queryByRole("button", { name: /Turn on/ })).toBeNull();
    expect(screen.getByRole("button", { name: "See in Agents" })).toBeTruthy();
  });
});

describe("fixing the hooks of Gemini CLI", () => {
  const fixedAnswer = (id: string) => ({
    seen: [wiredOne(id, { wired: true, hooks: { on: true, at: GEMINI_AT } })],
  });

  const lost = (plugged: boolean) =>
    lostOne("gemini-cli", { name: "Gemini CLI", hooks: { ...strayHooks(), plugged } });

  it("takes out the hooks the extension brings and says so", async () => {
    ipc.answer = () => Promise.resolve(fixedAnswer("gemini-cli"));
    const one = lost(true);

    const { said } = await mendOne({ one, parts: partsIn(one, "lost") });

    expect(sent("mend")[0].args).toEqual({
      id: "gemini-cli",
      ask: { connection: "/old/tisty", hooks: ["/old/tisty"], hooksOut: true },
    });
    expect(said.done).toContain(t("mendHooksOutExtension"));
    expect(said.done).not.toContain(t("mendHooksOut"));
  });

  it("says the plugin's words for Claude Code", async () => {
    ipc.answer = () => Promise.resolve(fixedAnswer("claude-code"));
    const one = lostOne("claude-code", { hooks: { ...strayHooks(), plugged: true } });

    const { said } = await mendOne({ one, parts: partsIn(one, "lost") });

    expect(said.done).toContain(t("mendHooksOut"));
    expect(said.done).not.toContain(t("mendHooksOutExtension"));
  });

  it("learns the extension brings the hooks from hooksByExtension", async () => {
    const one = lost(false);
    ipc.answer = () => Promise.resolve({ seen: [one], hooks: { code: "hooksByExtension" } });

    const { said } = await mendOne({ one, parts: partsIn(one, "lost") });

    expect(said.brings).toBe(true);
  });

  it("learns the extension no longer brings them from hooksNotByExtension", async () => {
    const one = lost(true);
    ipc.answer = () => Promise.resolve({ seen: [one], hooks: { code: "hooksNotByExtension" } });

    const { said } = await mendOne({ one, parts: partsIn(one, "lost") });

    expect(said.brings).toBe(false);
  });

  it("leaves brings unsaid for any other refusal", async () => {
    const one = lost(false);
    ipc.answer = () => Promise.resolve({ seen: [one], hooks: { code: "hooksApart", name: "/s" } });

    const { said } = await mendOne({ one, parts: partsIn(one, "lost") });

    expect(said.brings).toBeUndefined();
  });
});

describe("adding the hooks of Gemini CLI", () => {
  it("does not add them and says the extension brings them when the list already says so", async () => {
    const told = await addExtras([gemini({ plugged: true })], false);

    expect(sent("hook")).toHaveLength(0);
    expect(told).toEqual([{ id: "gemini-cli", name: "Gemini CLI", done: t("extrasByExtension") }]);
  });

  it("says it with the plugin's word for Claude Code", async () => {
    const told = await addExtras([claude({ plugged: true })], false);

    expect(told[0].done).toBe(t("extrasByPlugin"));
  });

  it("learns from the refusal that the extension brings them", async () => {
    ipc.answer = () => Promise.reject({ code: "hooksByExtension" });

    const told = await addExtras([gemini()], false);

    expect(told).toEqual([
      { id: "gemini-cli", name: "Gemini CLI", done: t("extrasByExtension"), brings: true },
    ]);
  });

  it("keeps the unread extension record apart from other failures", async () => {
    ipc.answer = () => Promise.reject({ code: "hooksExtensionUnread", name: "/e.json" });
    const told = await addExtras([gemini()], false);
    expect(told[0].recordUnread).toBe(true);
    expect(told[0].failed?.[0].why).toContain("/e.json");

    ipc.answer = () => Promise.reject({ code: "hooksRecordUnread", name: "/p.json" });
    const plugin = await addExtras([claude()], false);
    expect(plugin[0].recordUnread).toBe(true);

    ipc.answer = () => Promise.reject({ code: "cannotWrite", name: "disk" });
    const other = await addExtras([gemini()], false);
    expect(other[0].recordUnread).toBe(false);
  });

  it("writes them and says so when nothing brings them", async () => {
    const told = await addExtras([gemini()], false);

    expect(sent("hook").map((one) => one.args)).toEqual([{ id: "gemini-cli" }]);
    expect(told[0]).toEqual({
      id: "gemini-cli",
      name: "Gemini CLI",
      done: t("mendHooks"),
      wrote: true,
    });
    expect(within(document.body).queryByText("x")).toBeNull();
  });
});

describe("the parts view of a join", () => {
  it("shows what is read once, outside the ticks, and the hooks tick does not repeat it", async () => {
    render(<JoinAsk all={[claude()]} held={false} onYes={() => {}} onNo={() => {}} />);
    await userEvent.click(screen.getByRole("button", { name: "Choose by parts" }));

    const lines = screen.getAllByText(t("hooksAskPlugin"));
    expect(lines).toHaveLength(1);
    expect(lines[0].closest("label")).toBeNull();
    expect(lines[0].closest("[role=checkbox]")).toBeNull();
    expect(screen.getByRole("checkbox")).toBeTruthy();
  });
});
