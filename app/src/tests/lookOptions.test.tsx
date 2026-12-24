import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import type { PluginTheme } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));
vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  COMMUNITY_PLUGINS: true,
}));

import { t } from "../locales";
import { setOpen } from "../plugins/host";
import { chooseTheme } from "../plugins/theming";
import LookOptions from "../ui/LookOptions";
import { chooseLook, chooseRightBar, chooseTone, dressNow } from "../windowLook";

const THEME: PluginTheme = { light: { bg: "#fbf7f0" }, dark: { bg: "#1d1a16" } };

const themed: OpenPlugin = {
  id: "paper",
  name: "Paper",
  contributes: { commands: [], views: [], bars: [], blocks: [] },
  granted: [],
  theme: THEME,
};

const reset = () => {
  chooseLook("harmony");
  chooseTone(null);
  chooseRightBar("tabs");
  chooseTheme(null);
  setOpen(null);
  localStorage.clear();
};

beforeEach(reset);
afterEach(() => {
  cleanup();
  reset();
});

const radios = (group: string) =>
  within(screen.getByRole("radiogroup", { name: group })).getAllByRole(
    "radio",
  ) as HTMLInputElement[];
const radio = (group: string, name: string) =>
  within(screen.getByRole("radiogroup", { name: group })).getByRole("radio", {
    name,
  }) as HTMLInputElement;
const look = (name: string) => radio(t("windowLook"), name);
const tone = (name: string) => radio(t("windowTone"), name);
const kept = () => JSON.parse(localStorage.getItem("tisty.windowLook") ?? "{}");

describe("LookOptions", () => {
  it("keeps the chosen theme and marks its own tone while the person has picked none", () => {
    render(<LookOptions />);
    expect(look(t("lookHarmony")).checked).toBe(true);
    expect(tone(t("windowToneCool")).checked).toBe(true);

    fireEvent.click(look(t("lookSerene")));

    expect(kept()).toMatchObject({ look: "serene", tone: null });
    expect(look(t("lookSerene")).checked).toBe(true);
    expect(tone(t("windowToneWarm")).checked).toBe(true);
  });

  it("keeps a picked tone across a change of theme", () => {
    render(<LookOptions />);

    fireEvent.click(tone(t("windowToneNeutral")));
    expect(kept()).toMatchObject({ look: "harmony", tone: "neutral" });

    fireEvent.click(look(t("lookSerene")));

    expect(kept()).toMatchObject({ look: "serene", tone: "neutral" });
    expect(dressNow().tone).toBe("neutral");
    expect(tone(t("windowToneNeutral")).checked).toBe(true);
    expect(tone(t("windowToneWarm")).checked).toBe(false);
  });

  it("holds the tone and says why while a plugin's colours are chosen", () => {
    setOpen([themed]);
    chooseTheme(themed.id);
    render(<LookOptions />);

    expect(radios(t("windowTone")).map((one) => one.disabled)).toEqual([true, true, true]);
    expect(radios(t("windowLook")).map((one) => one.disabled)).toEqual([
      false,
      false,
      false,
      false,
    ]);
    expect(screen.getByText(t("windowToneRuled")).closest('[data-note="sys"]')).not.toBeNull();
  });

  it("leaves the tone free while the themed plugin is open and not chosen", () => {
    setOpen([themed]);
    render(<LookOptions />);

    expect(radios(t("windowTone")).some((one) => one.disabled)).toBe(false);
    expect(screen.queryByText(t("windowToneRuled"))).toBeNull();
  });

  it("offers four themes", () => {
    render(<LookOptions />);

    expect(radios(t("windowLook")).map((one) => one.value)).toEqual([
      "harmony",
      "serene",
      "symmetry",
      "classic",
    ]);
    expect(look(t("lookClassic")).checked).toBe(false);
  });

  it("hides the tone in Classic and brings the chosen one back after it", () => {
    const { container } = render(<LookOptions />);
    fireEvent.click(tone(t("windowToneNeutral")));

    fireEvent.click(look(t("lookClassic")));

    expect(screen.queryByRole("radiogroup", { name: t("windowTone") })).toBeNull();
    expect(container.querySelectorAll("[data-line]")).toHaveLength(2);
    expect(kept()).toMatchObject({ look: "classic", tone: "neutral" });

    fireEvent.click(look(t("lookSerene")));

    expect(tone(t("windowToneNeutral")).checked).toBe(true);
  });

  it("keeps the shape picked for the right bar", () => {
    render(<LookOptions />);
    const shapes = screen.getByRole("combobox", { name: t("rightBar") }) as HTMLSelectElement;
    expect(shapes.value).toBe("tabs");

    fireEvent.change(shapes, { target: { value: "rail" } });

    expect(kept()).toMatchObject({ rightBar: "rail" });
  });

  it("offers the theme, the tone and the right bar, leaving transparency to its own row", () => {
    const { container } = render(<LookOptions />);

    expect(container.querySelectorAll("[data-line]")).toHaveLength(3);
    expect(screen.getAllByRole("radiogroup").map((one) => one.getAttribute("aria-label"))).toEqual([
      t("windowLook"),
      t("windowTone"),
    ]);
    expect(screen.queryByRole("switch")).toBeNull();
    expect(screen.queryByRole("checkbox")).toBeNull();
    expect(screen.getAllByRole("combobox")).toHaveLength(1);
  });
});
