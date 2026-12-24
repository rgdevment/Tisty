import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Kept, Row } from "../api/pluginKeeping";
import type { OpenPlugin } from "../api/pluginOpened";
import { PLUGINS } from "../featureFlags";
import { adopt, fill, t } from "../locales";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args?: Record<string, unknown> }[],
  answers: {} as Record<string, () => unknown>,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: async (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args });
    return ipc.answers[cmd]?.() ?? null;
  },
}));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => {}) }));
vi.mock("../plugins/frame", async (real) => ({
  ...(await real<typeof import("../plugins/frame")>()),
  mountPlugin: (into: HTMLElement) => {
    const frame = document.createElement("iframe");
    into.append(frame);
    return { frame, bridge: { stopped: false, heard: true }, stop: () => frame.remove() };
  },
}));

import { setOpen } from "../plugins/host";
import PluginShut from "../plugins/PluginShut";
import PluginStage from "../plugins/PluginStage";
import { dismissShut } from "../plugins/shut";

const board: OpenPlugin = {
  id: "board",
  name: "Board",
  granted: ["ui.views"],
  contributes: {
    commands: [],
    views: [{ id: "main", title: "Board", entry: "view.html", place: "sidebar" }],
    bars: [],
    blocks: [],
  },
} as unknown as OpenPlugin;

const row = (over: Partial<Row>): Row => ({
  id: "board",
  name: "Board",
  version: "1.0.0",
  provenance: "reviewed",
  official: false,
  standing: "ready",
  why: null,
  about: null,
  repository: null,
  failed: false,
  stopped: false,
  turnedOff: false,
  granted: [],
  off: [],
  ...over,
});

const changing = {
  key: "tasks.write",
  id: "tasks.write",
  required: true,
  class: "medium",
  changesTisty: false,
  reach: "everything",
  chosen: null,
  within: null,
  why: null,
} as const;

const kept = (over: Partial<Row>): Kept =>
  ({ row: row(over), paused: null, package: null }) as Kept;
const called = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const closesWith = async (answer: () => unknown) => {
  ipc.answers.plugin_kept = answer;
  const onGone = vi.fn();
  act(() => setOpen([board]));
  render(
    <>
      <PluginStage plugin="board" view="main" onGone={onGone} />
      <PluginShut />
    </>,
  );
  act(() => setOpen([]));
  await waitFor(() => expect(onGone).toHaveBeenCalledOnce());
  await act(async () => {});
};
const note = () => document.querySelector("[data-shut]");

beforeEach(() => {
  ipc.calls = [];
  ipc.answers = { plugins_open: () => [board] };
  adopt("en");
});
afterEach(() => {
  cleanup();
  dismissShut("board");
  setOpen(null);
});

describe.each(["en", "es", "fr"] as const)(
  "a view that closes under the person, in %s",
  (tongue) => {
    beforeEach(() => adopt(tongue));

    it("says which needed permission was taken from it, and leads to it", async () => {
      await closesWith(() => kept({ standing: "short", off: [changing] }));

      expect(note()?.textContent).toContain(fill("pluginShut", "Board"));
      expect(note()?.textContent).toContain(fill("pluginShortWhy", t("pluginCanTasksWrite")));
      await userEvent.click(screen.getByRole("button", { name: t("pluginLacksAsk") }));
      expect(called("plugin_configure")[0]?.args).toEqual({
        id: "board",
        permission: "tasks.write",
      });
    });

    it("says the person turned it off, and turns it on again from there", async () => {
      await closesWith(() => kept({ turnedOff: true }));

      expect(note()?.textContent).toContain(t("pluginTurnedOffWhy"));
      await userEvent.click(screen.getByRole("button", { name: t("pluginTurnOn") }));

      expect(called("plugin_turn_on")[0]?.args).toEqual({ id: "board" });
      if (PLUGINS) await waitFor(() => expect(note()).toBeNull());
    });
  },
);

describe("a view that closes under the person", () => {
  it("says that Tisty stopped it", async () => {
    await closesWith(() => kept({ stopped: true }));

    expect(note()?.textContent).toContain(t("pluginStoppedWhy"));
    expect(screen.getByRole("button", { name: t("pluginTurnOn") })).toBeTruthy();
  });

  it.each([
    ["it was removed", () => Promise.reject(new Error("gone"))],
    ["it is open and only lost that view", () => kept({})],
  ])("says nothing when %s", async (_why, answer) => {
    await closesWith(answer);

    expect(note()).toBeNull();
  });

  it("is closed by the person, and its settings are offered when only they explain it", async () => {
    await closesWith(() => kept({ withdrawn: { reason: "security", why: "It leaked" } }));

    await userEvent.click(screen.getByRole("button", { name: t("pluginConfigure") }));
    expect(called("plugin_configure")).toHaveLength(1);
    await userEvent.click(screen.getByRole("button", { name: t("close") }));
    expect(note()).toBeNull();
  });

  it("follows what the person changes meanwhile", async () => {
    const reading = { ...changing, key: "docs.read", id: "docs.read" };
    let now = kept({ standing: "short", off: [changing, reading] });
    await closesWith(() => now);
    expect(note()?.textContent).toContain(t("pluginCanTasksWrite"));

    now = kept({ standing: "short", off: [reading] });
    await act(async () => setOpen([]));

    expect(note()?.textContent).not.toContain(t("pluginCanTasksWrite"));
    await userEvent.click(screen.getByRole("button", { name: t("pluginLacksAsk") }));
    expect(called("plugin_configure")[0]?.args).toMatchObject({ permission: "docs.read" });

    ipc.answers.plugin_kept = () => Promise.reject({ code: "gone" });
    await act(async () => setOpen([]));
    expect(note()).toBeNull();
  });

  it("says why its button could not, and stays", async () => {
    await closesWith(() => kept({ turnedOff: true }));
    ipc.answers.plugin_turn_on = () => Promise.reject({ code: "unwritable" });

    await userEvent.click(screen.getByRole("button", { name: t("pluginTurnOn") }));

    expect(note()?.querySelector(".text-urgent")?.textContent).toBeTruthy();
  });

  it("is not told once the plugin is open again", async () => {
    let answers: (said: Kept) => void = () => {};
    await closesWith(() => new Promise<Kept>((done) => (answers = done)));
    act(() => setOpen([board]));

    await act(async () => answers(kept({ turnedOff: true })));

    expect(note()).toBeNull();
  });

  it("is told when the person comes back from the settings they shut it in", async () => {
    ipc.answers.plugin_kept = () => kept({ standing: "short", off: [changing] });
    act(() => setOpen([board]));
    const onGone = vi.fn();
    const stage = <PluginStage plugin="board" view="main" onGone={onGone} />;
    const { rerender } = render(stage);
    rerender(<PluginShut />);
    act(() => setOpen([]));
    await act(async () => {});
    expect(note()).toBeNull();

    rerender(
      <>
        {stage}
        <PluginShut />
      </>,
    );

    await waitFor(() => expect(onGone).toHaveBeenCalledOnce());
    await waitFor(() => expect(note()?.textContent).toContain(t("pluginCanTasksWrite")));
  });
});
