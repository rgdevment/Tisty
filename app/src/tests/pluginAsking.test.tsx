import { act, cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  pluginLinkedApprove: vi.fn(async () => undefined),
  pluginLinkedWithdraw: vi.fn(async () => undefined),
  callToken: () => "token",
}));
const heard = vi.hoisted(() => new Map<string, () => void>());
vi.mock("../api/events", () => ({
  onTold: async (word: string, then: () => void) => {
    heard.set(word, then);
    return () => heard.delete(word);
  },
}));

import { pluginCall, pluginLinkedApprove } from "../api/plugins";
import { fill, t } from "../locales";
import { NUMBERS } from "../plugins/api";
import { granted, openBridge } from "../plugins/bridge";
import { handOf } from "../plugins/gesture";
import { ASK_METHOD, asksTargets, forgetDeclined, takenBack } from "../plugins/linkedAsking";
import { proposes } from "../plugins/linkedProposing";
import { CHECK_LINKED, reads } from "../plugins/methods";
import PluginAsking from "../ui/PluginAsking";
import { SETTLES_MS } from "../ui/settled";

const call = vi.mocked(pluginCall);
const approve = vi.mocked(pluginLinkedApprove);

const RULES = "{home}/.claude/CLAUDE.md";
const SKILLS = "{home}/.claude/skills/**";
const at = (pattern: string) => pattern.replace("{home}", "C:/Users/me");
const told = (pattern: string, approved = false, inside: string[] = []) => ({
  pattern,
  at: at(pattern),
  approved,
  inside,
});

const plugin = (granted: string[]): OpenPlugin =>
  ({ id: "acme", name: "Acme", granted, hears: [] }) as unknown as OpenPlugin;

const ask = (
  args: unknown = {},
  { granted = ["linked.status", "linked.read"], allowed = () => true, signal = undefined } = {} as {
    granted?: string[];
    allowed?: () => boolean;
    signal?: AbortSignal;
  },
) => asksTargets(plugin(granted), handOf(allowed))[ASK_METHOD].run(args, signal);

async function checked(held: string[], method: string = CHECK_LINKED) {
  const channel = new MessageChannel();
  const grants = held.map((permission) => ({ permission }));
  openBridge(channel.port1, {
    methods: {
      ...reads("acme"),
      ...asksTargets(
        plugin(held),
        handOf(() => false),
      ),
      ...proposes(
        plugin(held),
        handOf(() => false),
      ),
    },
    grants: granted(grants, grants),
    onStopped: () => undefined,
  });
  const reply = new Promise((done) => {
    channel.port2.onmessage = (event) => done(JSON.parse(event.data));
  });
  channel.port2.postMessage(JSON.stringify({ jsonrpc: "2.0", id: 1, method }));
  const said = await reply;
  channel.port1.close();
  channel.port2.close();
  return said;
}

const yesButton = (marked: number) =>
  screen.getByRole("button", {
    name: fill("pluginTargetsYes", String(marked)),
  }) as HTMLButtonElement;
const noButton = () => screen.getByRole("button", { name: t("pluginTargetsNo") });

const front = vi.spyOn(document, "hasFocus");

const settle = () => act(() => new Promise((done) => setTimeout(done, SETTLES_MS + 50)));

beforeEach(() => {
  front.mockReturnValue(true);
  call.mockReset();
  approve.mockClear();
  forgetDeclined();
});
afterEach(cleanup);

describe("a plugin asks for files outside Tisty", () => {
  it("shows the person where each one is on this computer, in Tisty's own colours, none marked", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES), told(SKILLS)]);
    const answered = ask();

    const dialog = await screen.findByRole("dialog", { name: fill("pluginTargetsTitle", "Acme") });
    expect(dialog.closest(".tisty-own")).not.toBeNull();
    for (const one of [RULES, SKILLS]) {
      const box = within(dialog).getByRole("checkbox", { name: at(one) }) as HTMLInputElement;
      expect(box.checked).toBe(false);
    }

    await settle();
    expect(yesButton(0).disabled).toBe(true);
    await userEvent.click(noButton());
    await expect(answered).resolves.toStrictEqual({ answer: "declined", approved: [] });
    expect(approve).not.toHaveBeenCalled();
  });

  it("lists whole folders before single files", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES), told(SKILLS)]);
    const answered = ask();
    await screen.findByRole("dialog");
    const names = screen.getAllByRole("listitem").map((one) => one.textContent);
    expect(names.indexOf(at(SKILLS))).toBeLessThan(names.indexOf(at(RULES)));
    await settle();
    await userEvent.keyboard("{Escape}");
    await answered;
  });

  it("approves what the person marked, and tells the plugin the names alone", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES), told(SKILLS)]);
    const answered = ask();

    await screen.findByRole("dialog");
    await settle();
    await userEvent.click(screen.getByRole("checkbox", { name: at(RULES) }));
    await userEvent.click(yesButton(1));

    await expect(answered).resolves.toStrictEqual({ answer: "done", approved: [RULES] });
    expect(approve).toHaveBeenCalledExactlyOnceWith("acme", [RULES]);
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("marks them all at once, saying how many they are", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES), told(SKILLS)]);
    const answered = ask();
    await screen.findByRole("dialog");
    await settle();
    const all = screen.getByRole("checkbox", { name: fill("pluginTargetsAll", "2") });
    await userEvent.click(all);
    await userEvent.click(all);
    expect(yesButton(0).disabled).toBe(true);
    await userEvent.click(all);
    await userEvent.click(yesButton(2));
    await expect(answered).resolves.toStrictEqual({
      answer: "done",
      approved: [RULES, SKILLS].sort(),
    });
  });

  it("takes no answer, yes or no, before the person could see the question", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES)]);
    const answered = ask();

    await screen.findByRole("dialog");
    expect(document.activeElement).toBe(screen.getByRole("heading"));
    await userEvent.keyboard("{Escape}");
    await userEvent.click(noButton());
    await userEvent.click(screen.getByRole("checkbox", { name: at(RULES) }));
    expect(yesButton(1).disabled).toBe(true);
    expect(screen.getByRole("dialog")).toBeTruthy();

    await settle();
    expect(yesButton(1).disabled).toBe(false);
    await userEvent.keyboard("{Escape}");
    await expect(answered).resolves.toStrictEqual({ answer: "declined", approved: [] });
  });

  it("is answered by no key meant for what was there before, however late it comes", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES)]);
    const answered = ask();
    await screen.findByRole("dialog");
    await settle();
    await userEvent.keyboard("{Enter} a{Enter} ");
    expect(screen.getByRole("dialog")).toBeTruthy();
    expect(document.activeElement).toBe(screen.getByRole("heading"));

    await userEvent.tab({ shift: true });
    expect(document.activeElement).toBe(noButton());
    await userEvent.keyboard("{Enter}");
    await expect(answered).resolves.toEqual({ answer: "declined", approved: [] });
  });

  it("starts the wait over with a press made too soon, and while the window is away", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES)]);
    const answered = ask();
    await screen.findByRole("dialog");
    await act(() => new Promise((done) => setTimeout(done, SETTLES_MS / 2)));
    await userEvent.click(screen.getByRole("checkbox", { name: at(RULES) }));
    await act(() => new Promise((done) => setTimeout(done, SETTLES_MS / 2 + 50)));
    expect(yesButton(1).disabled).toBe(true);

    act(() => void window.dispatchEvent(new Event("blur")));
    await settle();
    expect(yesButton(1).disabled).toBe(true);

    front.mockReturnValue(false);
    act(() => void window.dispatchEvent(new Event("focus")));
    await settle();
    expect(yesButton(1).disabled).toBe(true);
    front.mockReturnValue(true);
    act(() => void window.dispatchEvent(new Event("focus")));
    await settle();
    expect(yesButton(1).disabled).toBe(false);
    await userEvent.keyboard("{Escape}");
    await answered;
  });

  it("answers in the order of the characters, not of the machine's language", async () => {
    const UPPER = "{home}/.claude/Zones.md";
    const LOWER = "{home}/.claude/agents/**";
    render(<PluginAsking />);
    call.mockResolvedValue([told(LOWER, true), told(UPPER)]);
    const answered = ask();
    await screen.findByRole("dialog");
    await settle();
    await userEvent.click(screen.getByRole("checkbox", { name: at(UPPER) }));
    await userEvent.click(yesButton(1));
    await expect(answered).resolves.toStrictEqual({ answer: "done", approved: [UPPER, LOWER] });
  });

  it("does not ask for what is already approved", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES, true)]);
    await expect(ask()).resolves.toStrictEqual({ answer: "done", approved: [RULES] });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("takes one no for every name of that plugin, however it asks next", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES)]);
    const first = ask();
    await screen.findByRole("dialog");
    await settle();
    await userEvent.click(noButton());
    await first;

    call.mockResolvedValue([told(SKILLS)]);
    await expect(ask({ patterns: [SKILLS] })).resolves.toStrictEqual({
      answer: "declined",
      approved: [],
    });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("does not ask again for a name left unmarked, but may ask for another", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES), told(SKILLS)]);
    const first = ask();
    await screen.findByRole("dialog");
    await settle();
    await userEvent.click(screen.getByRole("checkbox", { name: at(RULES) }));
    await userEvent.click(yesButton(1));
    await first;

    call.mockResolvedValue([told(RULES, true), told(SKILLS)]);
    await expect(ask()).resolves.toStrictEqual({ answer: "done", approved: [RULES] });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("is refused while the plugin is out of sight, before anything is shown", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES)]);
    await expect(ask({}, { allowed: () => false })).rejects.toMatchObject({ code: "denied" });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("is refused while another dialog is up, so it never waits armed under it", async () => {
    render(
      <>
        <div role="dialog" aria-modal="true" aria-label="another" />
        <PluginAsking />
      </>,
    );
    call.mockResolvedValue([told(RULES)]);
    await expect(ask()).rejects.toMatchObject({ code: "busy" });
  });

  it("goes away with the plugin, and that is not a no", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES)]);
    const halt = new AbortController();
    const answered = ask({}, { signal: halt.signal });
    await screen.findByRole("dialog");
    act(() => halt.abort());
    await expect(answered).resolves.toStrictEqual({ answer: "declined", approved: [] });
    expect(screen.queryByRole("dialog")).toBeNull();

    const again = ask();
    expect(await screen.findByRole("dialog")).toBeTruthy();
    await settle();
    await userEvent.keyboard("{Escape}");
    await again;
  });

  it("stays and says so when the approval could not be kept", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES)]);
    approve.mockRejectedValueOnce({ code: "unwritable" });
    const answered = ask();
    await screen.findByRole("dialog");
    await settle();
    await userEvent.click(screen.getByRole("checkbox", { name: at(RULES) }));
    await userEvent.click(yesButton(1));
    expect((await screen.findByRole("alert")).textContent).toBe(t("pluginNoUnwritable"));
    await userEvent.click(noButton());
    await expect(answered).resolves.toStrictEqual({ answer: "failed", approved: [] });

    const again = ask();
    await screen.findByRole("dialog");
    await settle();
    await userEvent.click(noButton());
    await expect(again).resolves.toStrictEqual({ answer: "declined", approved: [] });
  });

  it("shows a file inside a marked folder as given with it, and tells the plugin so", async () => {
    render(<PluginAsking />);
    const ONE = "{home}/.claude/skills/one/SKILL.md";
    call.mockResolvedValue([told(ONE, false, [SKILLS]), told(SKILLS), told(RULES)]);
    const answered = ask();
    await screen.findByRole("dialog");
    await settle();
    await userEvent.click(screen.getByRole("checkbox", { name: at(SKILLS) }));
    const box = screen.getByRole("checkbox", { name: at(ONE) }) as HTMLInputElement;
    expect([box.checked, box.disabled]).toEqual([true, true]);
    await userEvent.click(yesButton(2));
    await expect(answered).resolves.toStrictEqual({
      answer: "done",
      approved: [ONE, SKILLS].sort(),
    });
    expect(approve).toHaveBeenCalledExactlyOnceWith("acme", [SKILLS]);
  });

  it.each(["closing", "withdrawn"])("takes the window going away as a no (%s)", async (word) => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES)]);
    const answered = ask();
    await screen.findByRole("dialog");
    act(() => heard.get(word)?.());
    await expect(answered).resolves.toStrictEqual({ answer: "declined", approved: [] });
    await expect(ask()).resolves.toStrictEqual({ answer: "declined", approved: [] });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("does not ask again for what the person took back", async () => {
    render(<PluginAsking />);
    takenBack("acme", RULES);
    call.mockResolvedValue([told(RULES)]);
    await expect(ask()).resolves.toStrictEqual({ answer: "declined", approved: [] });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("gives the focus back once the window answers again", async () => {
    const { container } = render(
      <>
        <input aria-label="words" />
        <PluginAsking />
      </>,
    );
    const words = screen.getByLabelText("words");
    words.focus();
    call.mockResolvedValue([told(RULES)]);
    const answered = ask();
    await screen.findByRole("dialog");
    await settle();
    let inert = true;
    words.addEventListener("focus", () => {
      inert = words.closest("[inert]") !== null;
    });
    await userEvent.keyboard("{Escape}");
    await answered;
    expect(document.activeElement).toBe(words);
    expect(inert).toBe(false);
    expect(container.querySelector("[inert]")).toBeNull();
  });

  it("leaves the window's own buttons live", async () => {
    render(
      <main>
        <div data-chrome>
          <button type="button">close</button>
        </div>
        <section>
          <button type="button">task</button>
        </section>
        <PluginAsking />
      </main>,
    );
    call.mockResolvedValue([told(RULES)]);
    const answered = ask();
    await screen.findByRole("dialog");
    expect(screen.getByText("close").closest("[inert]")).toBeNull();
    expect(screen.getByText("task").closest("[inert]")).not.toBeNull();
    await settle();
    await userEvent.keyboard("{Escape}");
    await answered;
  });

  it("answers one question of a plugin at a time, whichever frame asks", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES)]);
    const first = ask();
    await expect(ask()).rejects.toMatchObject({ code: "busy" });
    await screen.findByRole("dialog");
    await settle();
    await userEvent.keyboard("{Escape}");
    await first;
  });

  it("leaves the rest of the window inert while it asks, and as it was after", async () => {
    const { container } = render(<PluginAsking />);
    call.mockResolvedValue([told(RULES)]);
    const answered = ask();
    const dialog = await screen.findByRole("dialog");
    expect(container.hasAttribute("inert")).toBe(true);
    expect(dialog.closest("[inert]")).toBeNull();
    await settle();
    await userEvent.keyboard("{Escape}");
    await answered;
    expect(container.hasAttribute("inert")).toBe(false);
  });

  it("says it only writes by proposing, when it may write", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES)]);
    const answered = ask({}, { granted: ["linked.write"] });
    await screen.findByRole("dialog");
    expect(screen.getByText(t("pluginTargetsWrite"))).toBeTruthy();
    expect(screen.queryByText(t("pluginTargetsRead"))).toBeNull();
    await settle();
    await userEvent.keyboard("{Escape}");
    await answered;
  });

  it("says declined after a no, and keeps the names it already had", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES, true), told(SKILLS)]);
    const first = ask();
    await screen.findByRole("dialog");
    await settle();
    await userEvent.click(noButton());
    await expect(first).resolves.toStrictEqual({ answer: "declined", approved: [RULES] });

    await expect(ask()).resolves.toStrictEqual({ answer: "declined", approved: [RULES] });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it.each(["linked.status", "linked.read", "linked.write", "linked.resolve"])(
    "answers linked.check to a plugin that holds %s alone",
    async (permission) => {
      const status = { items: [], next: null };
      call.mockResolvedValue(status);
      const method = asksTargets(
        plugin([permission]),
        handOf(() => false),
      )[CHECK_LINKED];
      expect(method.permission).toBe(permission);
      expect(method.patient).toBeUndefined();

      await expect(checked([permission])).resolves.toMatchObject({ id: 1, result: status });
      expect(call).toHaveBeenCalledExactlyOnceWith("acme", CHECK_LINKED, {}, "token");
    },
  );

  it("denies linked.check to a plugin that holds no linked permission", async () => {
    await expect(checked([])).resolves.toMatchObject({
      error: { code: NUMBERS.denied, message: "denied" },
    });
    expect(call).not.toHaveBeenCalled();
  });

  it.each(["linked.read", "linked.status"])(
    "does not know a method named %s, though the permission keeps that name",
    async (method) => {
      const every = ["linked.status", "linked.read", "linked.write", "linked.resolve"];
      await expect(checked(every, method)).resolves.toMatchObject({
        error: { code: NUMBERS.unknown, message: "unknown" },
      });
      expect(call).not.toHaveBeenCalled();
    },
  );

  it("asks under a permission the plugin holds, and runs no clock", () => {
    const asked = (granted: string[]) =>
      asksTargets(
        plugin(granted),
        handOf(() => true),
      )[ASK_METHOD];
    expect(asked(["linked.read"]).permission).toBe("linked.read");
    expect(asked(["linked.resolve"]).permission).toBe("linked.resolve");
    expect(asked([]).permission).toBe("linked.status");
    expect(asked(["linked.read"]).patient).toBe(true);
  });
});
