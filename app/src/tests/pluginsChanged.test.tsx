import { act, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Told } from "../api/events";
import type { OpenPlugin } from "../api/pluginOpened";
import { PLUGINS } from "../featureFlags";

type Heard = (said: { payload: Told["pluginsChanged"] }) => void;

const heard = vi.hoisted(() => new Map<string, unknown>());
const open = vi.hoisted(() => vi.fn());
const call = vi.hoisted(() => vi.fn());

vi.mock("@tauri-apps/api/event", () => ({
  listen: (word: string, then: unknown) => {
    heard.set(word, then);
    return Promise.resolve(() => heard.delete(word));
  },
  emit: () => Promise.resolve(),
}));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    if (cmd === "plugins_open") return open();
    return cmd === "plugin_runs" ? Promise.resolve([]) : call(cmd);
  },
}));

import { handOf } from "../plugins/gesture";
import { held } from "../plugins/health";
import { openPlugins, setOpen } from "../plugins/host";
import { ASK_METHOD, asksTargets, forgetDeclined } from "../plugins/linkedAsking";
import PluginHost from "../plugins/PluginHost";

const plugin = (id: string): OpenPlugin => ({
  id,
  name: id,
  granted: ["linked.read"],
  contributes: { commands: [], views: [], bars: [], blocks: [] },
});

const changed = (payload: Told["pluginsChanged"]) =>
  act(async () => (heard.get("pluginsChanged") as Heard)({ payload }));

const RULES = "{home}/.claude/CLAUDE.md";

beforeEach(() => {
  heard.clear();
  open.mockReset().mockResolvedValue([plugin("acme"), plugin("other")]);
  call.mockReset().mockResolvedValue(null);
  forgetDeclined();
});
afterEach(() => setOpen(null));

describe("what a plugin's own window changed, heard where its frames run", () => {
  it.runIf(PLUGINS)("asks for the open list again and lets go of the one that left", async () => {
    render(<PluginHost />);
    await waitFor(() => expect(openPlugins()).toHaveLength(2));
    open.mockResolvedValue([plugin("other")]);

    await changed({ plugin: "acme", taken: null, stopped: false });

    await waitFor(() => expect(openPlugins().map((one) => one.id)).toEqual(["other"]));
  });

  it.runIf(PLUGINS)(
    "lets go of the frames of a stopped plugin that the list brings back",
    async () => {
      render(<PluginHost />);
      await waitFor(() => expect(heard.has("pluginsChanged")).toBe(true));
      const [stopped, other] = [vi.fn(), vi.fn()];
      const release = [held("acme", stopped), held("other", other)];

      await changed({ plugin: "acme", taken: null, stopped: true });
      await waitFor(() => expect(open).toHaveBeenCalled());
      await act(async () => undefined);

      expect(openPlugins().map((one) => one.id)).toEqual(["acme", "other"]);

      expect(stopped).toHaveBeenCalledTimes(1);
      expect(other).not.toHaveBeenCalled();
      for (const done of release) done();
    },
  );

  it("does not let the plugin ask again for a file the person took back there", async () => {
    render(<PluginHost />);
    await waitFor(() => expect(heard.has("pluginsChanged")).toBe(true));
    call.mockImplementation((cmd: string) =>
      Promise.resolve(
        cmd === "plugin_call"
          ? [{ pattern: RULES, at: "C:/CLAUDE.md", approved: false, inside: [] }]
          : null,
      ),
    );

    await changed({ plugin: "acme", taken: RULES, stopped: false });

    const asked = asksTargets(
      plugin("acme"),
      handOf(() => true),
    )[ASK_METHOD];
    await expect(asked.run({})).resolves.toEqual({ answer: "declined", approved: [] });
  });
});
