import { act, cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { OpenPlugin } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  pluginLinkedApprove: vi.fn(async () => undefined),
  callToken: () => "token",
}));

import { pluginCall, pluginLinkedApprove } from "../api/plugins";
import { fill, t } from "../locales";
import { ASK_METHOD, asksTargets, forgetDeclined } from "../plugins/linkedAsking";
import PluginAsking from "../ui/PluginAsking";
import { SETTLES_MS } from "../ui/settled";

const call = vi.mocked(pluginCall);
const approve = vi.mocked(pluginLinkedApprove);

const RULES = "{home}/.claude/CLAUDE.md";
const SKILLS = "{home}/.claude/skills/**";
const at = (pattern: string) => pattern.replace("{home}", "C:/Users/me");
const told = (pattern: string, approved = false) => ({ pattern, at: at(pattern), approved });

const plugin = (granted: string[]): OpenPlugin =>
  ({ id: "acme", name: "Acme", granted, hears: [] }) as unknown as OpenPlugin;

const ask = (
  args: unknown = {},
  { granted = ["linked.status", "linked.read"], allowed = () => true, signal = undefined } = {} as {
    granted?: string[];
    allowed?: () => boolean;
    signal?: AbortSignal;
  },
) => asksTargets(plugin(granted), allowed)[ASK_METHOD].run(args, signal);

const yesButton = (marked: number) =>
  screen.getByRole("button", {
    name: fill("pluginTargetsYes", String(marked)),
  }) as HTMLButtonElement;
const noButton = () => screen.getByRole("button", { name: t("pluginTargetsNo") });

const settle = () => act(() => new Promise((done) => setTimeout(done, SETTLES_MS + 50)));

beforeEach(() => {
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
    await expect(answered).resolves.toEqual({ approved: [] });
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

    await expect(answered).resolves.toEqual({ approved: [RULES] });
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
    await expect(answered).resolves.toEqual({ approved: [RULES, SKILLS].sort() });
  });

  it("takes no answer, yes or no, before the person could see the question", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES)]);
    const answered = ask();

    await screen.findByRole("dialog");
    expect(document.activeElement).toBe(noButton());
    await userEvent.keyboard("{Escape}");
    await userEvent.click(noButton());
    await userEvent.click(screen.getByRole("checkbox", { name: at(RULES) }));
    expect(yesButton(1).disabled).toBe(true);
    expect(screen.getByRole("dialog")).toBeTruthy();

    await settle();
    expect(yesButton(1).disabled).toBe(false);
    await userEvent.keyboard("{Escape}");
    await expect(answered).resolves.toEqual({ approved: [] });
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
    act(() => void window.dispatchEvent(new Event("focus")));
    await settle();
    expect(yesButton(1).disabled).toBe(false);
    await userEvent.keyboard("{Escape}");
    await answered;
  });

  it("does not ask for what is already approved", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue([told(RULES, true)]);
    await expect(ask()).resolves.toEqual({ approved: [RULES] });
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
    await expect(ask({ patterns: [SKILLS] })).resolves.toEqual({ approved: [] });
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
    await expect(ask()).resolves.toEqual({ approved: [RULES] });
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
    await expect(answered).resolves.toEqual({ approved: [] });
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
    const ended = answered.catch((problem: unknown) => problem);
    await screen.findByRole("dialog");
    await settle();
    await userEvent.click(screen.getByRole("checkbox", { name: at(RULES) }));
    await userEvent.click(yesButton(1));
    expect((await screen.findByRole("alert")).textContent).toBe(t("pluginNoUnwritable"));
    await userEvent.click(noButton());
    expect(await ended).toMatchObject({ code: "failed" });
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

  it("asks under a permission the plugin holds, and runs no clock", () => {
    const asked = (granted: string[]) => asksTargets(plugin(granted), () => true)[ASK_METHOD];
    expect(asked(["linked.read"]).permission).toBe("linked.read");
    expect(asked(["linked.resolve"]).permission).toBe("linked.resolve");
    expect(asked([]).permission).toBe("linked.status");
    expect(asked(["linked.read"]).patient).toBe(true);
  });
});
