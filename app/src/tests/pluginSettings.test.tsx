import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { PluginSetting } from "tisty-api";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import { adopt, fill, t } from "../locales";
import { spokenAs } from "../plugins/host";
import { onSettings } from "../plugins/settingsTold";
import PluginSettings from "../ui/PluginSettings";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  held: {} as Record<string, unknown>,
  told: [] as ((said: { payload: unknown }) => void)[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "plugin_settings") return Promise.resolve({ ...ipc.held });
    if (cmd === "plugin_setting_set") {
      ipc.held = { ...ipc.held, [args?.setting as string]: args?.value };
      return Promise.resolve({ ...ipc.held });
    }
    return Promise.resolve(null);
  },
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: (_: string, then: (said: { payload: unknown }) => void) => {
    ipc.told.push(then);
    return Promise.resolve(() => {});
  },
  emit: () => Promise.resolve(),
}));

const SETTINGS: PluginSetting[] = [
  { id: "compact", kind: "toggle", title: "Compact", default: false },
  {
    id: "columns",
    kind: "choice",
    title: "Columns",
    options: [
      { id: "three", title: "Three" },
      { id: "five", title: "Five" },
    ],
    default: "three",
  },
  { id: "label", kind: "text", title: "Label", default: "" },
  { id: "days", kind: "number", title: "Days", min: 1, max: 30, step: 1, default: 7 },
  { id: "home", kind: "folder", title: "Where it lives", hint: "One of your folders" },
];

const plugin = (granted: string[]): OpenPlugin => ({
  id: "kanban-board",
  name: "Kanban",
  granted,
  contributes: { commands: [], views: [], bars: [], blocks: [], settings: SETTINGS },
});

const PLACES = { lists: [], folders: [{ id: "01HQFOLDER", name: "Work / Boards" }] };

const drawn = (granted = ["settings.own"]) => {
  const saved = vi.fn();
  const failed = vi.fn();
  render(
    <PluginSettings
      plugin={plugin(granted)}
      places={PLACES}
      working={false}
      onReady={vi.fn()}
      onSaved={saved}
      onFailed={failed}
    />,
  );
  return { saved, failed };
};

const sets = () =>
  ipc.calls.filter((one) => one.cmd === "plugin_setting_set").map((one) => one.args);

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
  ipc.told = [];
  ipc.held = { compact: false, columns: "three", label: "", days: 7, home: null };
});

describe("PluginSettings", () => {
  it("draws nothing without settings.own, and asks Rust nothing", async () => {
    drawn([]);
    await Promise.resolve();
    expect(screen.queryByText(t("pluginSettings"))).toBeNull();
    expect(ipc.calls).toEqual([]);
  });

  it("draws each setting with Tisty's own control and its hint", async () => {
    drawn();
    expect(await screen.findByText(t("pluginSettings"))).toBeTruthy();
    expect(screen.getByRole("switch", { name: "Compact" })).toBeTruthy();
    expect(screen.getByRole("combobox", { name: "Columns" })).toBeTruthy();
    expect(screen.getByRole("textbox", { name: "Label" })).toBeTruthy();
    expect(screen.getByRole("spinbutton", { name: "Days" })).toBeTruthy();
    expect(screen.getByText("One of your folders")).toBeTruthy();
  });

  it("keeps a choice through Rust and says it was kept", async () => {
    const { saved } = drawn();
    await userEvent.click(await screen.findByRole("switch", { name: "Compact" }));
    await userEvent.selectOptions(screen.getByRole("combobox", { name: "Columns" }), "five");
    await waitFor(() => expect(saved).toHaveBeenCalledTimes(2));
    expect(sets()).toEqual([
      { id: "kanban-board", setting: "compact", value: true },
      { id: "kanban-board", setting: "columns", value: "five" },
    ]);
  });

  it("offers only Tisty's folders, and none as null", async () => {
    drawn();
    const home = await screen.findByRole("combobox", { name: "Where it lives" });
    expect([...home.querySelectorAll("option")].map((one) => one.textContent)).toEqual([
      t("pluginSettingFolderNone"),
      "Work / Boards",
    ]);
    await userEvent.selectOptions(home, "01HQFOLDER");
    await userEvent.selectOptions(
      await screen.findByRole("combobox", { name: "Where it lives" }),
      "",
    );
    await waitFor(() => expect(sets()).toHaveLength(2));
    expect(sets().map((one) => one.value)).toEqual(["01HQFOLDER", null]);
  });

  it("sends a text only once it is done, never half typed", async () => {
    drawn();
    const label = await screen.findByRole("textbox", { name: "Label" });
    await userEvent.type(label, "agent: x");
    expect(sets()).toEqual([]);
    fireEvent.blur(label);
    await waitFor(() =>
      expect(sets()).toEqual([{ id: "kanban-board", setting: "label", value: "agent: x" }]),
    );
  });

  it("sends a number as a number", async () => {
    drawn();
    const days = await screen.findByRole("spinbutton", { name: "Days" });
    await userEvent.clear(days);
    await userEvent.type(days, "12{Enter}");
    await waitFor(() =>
      expect(sets()).toEqual([{ id: "kanban-board", setting: "days", value: 12 }]),
    );
  });

  it("tells the failure and keeps what was shown", async () => {
    const { failed } = drawn();
    ipc.calls = [];
    const refusing = vi.spyOn(await import("../api/plugins"), "pluginSettingSet");
    refusing.mockRejectedValueOnce({ code: "pluginSettingInvalid" });
    await userEvent.click(await screen.findByRole("switch", { name: "Compact" }));
    await waitFor(() => expect(failed).toHaveBeenCalled());
    expect(screen.getByRole("switch", { name: "Compact" }).getAttribute("aria-checked")).toBe(
      "false",
    );
  });
});

describe("spokenAs", () => {
  it("words each setting and option in the language spoken, then the manifest's", () => {
    const words = spokenAs(
      {
        ...plugin(["settings.own"]),
        locales: {
          es: { settings: { columns: { title: "Columnas", options: { five: "Cinco" } } } },
        },
      },
      ["es", "en"],
    );
    const [, columns, label] = words.contributes.settings ?? [];
    expect(columns).toMatchObject({
      title: "Columnas",
      options: [
        { id: "three", title: "Three" },
        { id: "five", title: "Cinco" },
      ],
    });
    expect(label?.title).toBe("Label");
  });
});

describe("onSettings", () => {
  it("hears only its own plugin's change", async () => {
    const heard = vi.fn();
    const stop = onSettings("kanban-board", heard);
    await Promise.resolve();
    for (const tell of ipc.told) {
      tell({ payload: "weather-board" });
      tell({ payload: "kanban-board" });
    }
    expect(heard).toHaveBeenCalledOnce();
    stop();
  });
});

describe("a text setting, whose words the plugin reads", () => {
  const note = () => fill("pluginSettingsTheirs", "Kanban");
  const shown = async (over: Partial<OpenPlugin>, settings = SETTINGS) => {
    render(
      <PluginSettings
        plugin={{
          ...plugin(["settings.own"]),
          contributes: { commands: [], views: [], bars: [], blocks: [], settings },
          ...over,
        }}
        places={PLACES}
        working={false}
        onReady={vi.fn()}
        onSaved={vi.fn()}
        onFailed={vi.fn()}
      />,
    );
    await screen.findByRole("switch", { name: "Compact" });
  };

  it("says whose a community plugin that asks for one is", async () => {
    await shown({ provenance: "listed" });

    expect(screen.getByText(note())).toBeTruthy();
  });

  it.each([
    ["one of Tisty's own", { provenance: "reviewedToChangeTisty" } as const, SETTINGS],
    [
      "a community one with no text setting",
      { provenance: "listed" } as const,
      SETTINGS.filter((one) => one.kind !== "text"),
    ],
  ])("says nothing for %s", async (_whose, over, settings) => {
    await shown(over, settings);

    expect(screen.queryByText(note())).toBeNull();
  });
});
