import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { PluginTheme } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

const core = vi.hoisted(() => ({ invoke: vi.fn() }));
const material = vi.hoisted(() => ({ here: true }));

vi.mock("@tauri-apps/api/core", () => ({ invoke: core.invoke }));
vi.mock("../backing", () => ({ useMaterialHere: () => material.here }));
vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  PLUGINS: true,
  COMMUNITY_PLUGINS: true,
}));

import { t } from "../locales";
import { setOpen } from "../plugins/host";
import { chooseTheme } from "../plugins/theming";
import type { Run } from "../ui/Card";
import Translucent from "../ui/Translucent";
import { IDLE, type Working } from "../ui/working";
import { chooseLook, chooseTranslucent, dressNow } from "../windowLook";

const THEME: PluginTheme = { light: { bg: "#fbf7f0" }, dark: { bg: "#1d1a16" } };

const themed: OpenPlugin = {
  id: "paper",
  name: "Paper",
  contributes: { commands: [], views: [], bars: [], blocks: [] },
  granted: [],
  theme: THEME,
};

const echo = (command: string, args?: { on: boolean }) =>
  Promise.resolve(command === "keep_translucent" ? args?.on : null);

const run: Run = (_card, work, then) => {
  void (typeof work === "function" ? work() : work).then(then, () => {});
};
const tell = vi.fn();

const shown = (busy: Working = IDLE) => render(<Translucent busy={busy} run={run} tell={tell} />);
const knob = () => screen.getByRole("switch", { name: t("translucent") }) as HTMLButtonElement;
const checked = () => knob().getAttribute("aria-checked");
const sent = () => core.invoke.mock.calls.filter(([command]) => command === "keep_translucent");

beforeEach(async () => {
  material.here = true;
  core.invoke.mockReset().mockImplementation(echo);
  await chooseTranslucent(true);
  core.invoke.mockClear();
  tell.mockReset();
});

afterEach(async () => {
  cleanup();
  core.invoke.mockImplementation(echo);
  await chooseLook("harmony");
  chooseTheme(null);
  setOpen(null);
  localStorage.clear();
});

describe("Translucent", () => {
  it("draws nothing where there is no material to lay", () => {
    material.here = false;
    const { container } = shown();

    expect(container.innerHTML).toBe("");
  });

  it("draws nothing in Classic, and comes back with the choice made before", async () => {
    await chooseTranslucent(false);
    await chooseLook("classic");
    const { container } = shown();
    expect(container.innerHTML).toBe("");
    cleanup();

    await chooseLook("harmony");
    shown();

    expect(checked()).toBe("false");
  });

  it("shows what is chosen, keeps the change and says it was kept", async () => {
    shown();
    expect(checked()).toBe("true");

    fireEvent.click(knob());

    await waitFor(() => expect(checked()).toBe("false"));
    expect(sent()).toEqual([["keep_translucent", { on: false }]]);
    expect(dressNow().translucent).toBe(false);
    expect(tell).toHaveBeenLastCalledWith({ card: "translucent", text: t("settingsKept") });

    fireEvent.click(knob());

    await waitFor(() => expect(checked()).toBe("true"));
    expect(sent()).toHaveLength(2);
  });

  it("stays as it was when the choice cannot be kept", async () => {
    core.invoke.mockImplementation(() => Promise.reject(new Error("full")));
    shown();

    fireEvent.click(knob());
    await Promise.resolve();
    await Promise.resolve();

    expect(sent()).toHaveLength(1);
    expect(checked()).toBe("true");
    expect(dressNow().translucent).toBe(true);
    expect(tell).not.toHaveBeenCalled();
  });

  it("is held while its own change is being kept", () => {
    shown(new Map([["translucent", 0]]));

    expect(knob().disabled).toBe(true);
  });

  it("is held and says why while a plugin's colours are chosen", () => {
    setOpen([themed]);
    chooseTheme(themed.id);
    shown();

    expect(knob().disabled).toBe(true);
    expect(screen.getByText(t("translucentRuled")).closest('[data-note="sys"]')).not.toBeNull();

    fireEvent.click(knob());

    expect(sent()).toEqual([]);
  });
});
