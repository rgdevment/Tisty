import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import { hide, pluginViewKey, showAll } from "../hiding";
import { BRAIN_PLUGIN, setOpen } from "../plugins/host";
import { PLUGINS_WITHIN_MS, useBrainDrawer, useNativeBrain } from "../plugins/nativeBrain";
import { tellWent } from "../plugins/went";

const flags = vi.hoisted(() => ({ PLUGINS: true, BRAINSTY_PLUGIN: true }));
vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  get PLUGINS() {
    return flags.PLUGINS;
  },
}));
vi.mock("../officialPlugins", () => ({
  get BRAINSTY_PLUGIN() {
    return flags.BRAINSTY_PLUGIN;
  },
  AGENTS_PLUGIN: true,
}));

const brain: OpenPlugin = {
  id: BRAIN_PLUGIN,
  name: "Brainsty",
  contributes: {
    commands: [],
    views: [{ id: "brainsty", title: "Brainsty", icon: "map", entry: "index.html" }],
    bars: [],
    blocks: [],
  },
  granted: ["ui.views"],
};

beforeEach(() => {
  flags.PLUGINS = true;
  flags.BRAINSTY_PLUGIN = true;
  showAll();
  setOpen(null);
});
afterEach(() => {
  tellWent([]);
  showAll();
  setOpen(null);
});

describe("the native entry of the brain", () => {
  it("stands until its plugin draws the view, and comes back without it", () => {
    const { result } = renderHook(() => useNativeBrain());
    expect(result.current).toBe(true);
    act(() => setOpen([brain]));
    expect(result.current).toBe(false);
    act(() => setOpen([]));
    expect(result.current).toBe(true);
  });

  it("does not show for a moment, while the plugins load, what the person hid", () => {
    hide(pluginViewKey(BRAIN_PLUGIN, "brainsty"));
    const { result } = renderHook(() => useNativeBrain());
    expect(result.current).toBe(false);
    act(() => setOpen([]));
    expect(result.current).toBe(true);
  });

  it("stays where no plugin is ever loaded, whatever was hidden before", () => {
    flags.PLUGINS = false;
    hide(pluginViewKey(BRAIN_PLUGIN, "brainsty"));
    expect(renderHook(() => useNativeBrain()).result.current).toBe(true);
  });

  it("is never there in a build without the brain, whether the plugins load or not", () => {
    flags.BRAINSTY_PLUGIN = false;
    const { result } = renderHook(() => useNativeBrain());
    expect(result.current).toBe(false);
    act(() => setOpen([]));
    expect(result.current).toBe(false);
    act(() => setOpen([brain]));
    expect(result.current).toBe(false);
    flags.PLUGINS = false;
    expect(renderHook(() => useNativeBrain()).result.current).toBe(false);
  });
});

describe("the brain once the person turned its plugin off or removed it", () => {
  it("has no entry of Tisty's in its place, and gets the plugin's back when it is on again", () => {
    const entry = renderHook(() => useNativeBrain()).result;
    const drawer = renderHook(() => useBrainDrawer(true)).result;
    act(() => {
      setOpen([]);
      tellWent(["brainsty"]);
    });
    expect([entry.current, drawer.current]).toEqual([false, "gone"]);

    act(() => {
      tellWent([]);
      setOpen([brain]);
    });
    expect([entry.current, drawer.current]).toEqual([false, "plugin"]);
  });

  it("is still drawn by Tisty when the plugin only stopped, or another official went", () => {
    const entry = renderHook(() => useNativeBrain()).result;
    const drawer = renderHook(() => useBrainDrawer(true)).result;
    act(() => {
      setOpen([]);
      tellWent(["diary", "ideas"]);
    });
    expect([entry.current, drawer.current]).toEqual([true, "native"]);
  });

  it("is not drawn by Tisty either when the plugins are late", () => {
    vi.useFakeTimers();
    tellWent(["brainsty"]);
    const { result } = renderHook(() => useBrainDrawer(true));
    act(() => vi.advanceTimersByTime(PLUGINS_WITHIN_MS));
    expect(result.current).toBe("gone");
    vi.useRealTimers();
  });
});
