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
  lists: [] as string[],
  refuses: false,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "plugin_settings") return Promise.resolve({ ...ipc.held });
    if (cmd === "plugin_setting_set") {
      ipc.held = { ...ipc.held, [args?.setting as string]: args?.value };
      return Promise.resolve({ ...ipc.held });
    }
    if (cmd === "plugin_setting_lists") return Promise.resolve(ipc.lists);
    if (cmd === "plugin_secret_set") {
      if (ipc.refuses) return Promise.reject({ code: "pluginSecretUnkept" });
      ipc.held = { ...ipc.held, [args?.setting as string]: args?.value !== null };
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

describe("a secret and a list among the settings", () => {
  const TOKEN = "ghp_nobody-may-read-this";
  const theirs: PluginSetting[] = [
    { id: "token", kind: "secret", title: "GitHub token", host: "api.github.com" },
    { id: "into", kind: "list", title: "Make the tasks in" },
  ];
  const places = {
    lists: [
      { id: "01HQWORK", name: "Work" },
      { id: "01HQHOME", name: "Home" },
    ],
    folders: [],
  };
  const shown = (settings = theirs) => {
    const [saved, failed] = [vi.fn(), vi.fn()];
    const one = { ...plugin(["settings.own"]) };
    one.contributes = { ...one.contributes, settings };
    const { container, unmount } = render(
      <PluginSettings
        plugin={one}
        places={places}
        working={false}
        onReady={vi.fn()}
        onSaved={saved}
        onFailed={failed}
      />,
    );
    return { saved, failed, container, unmount };
  };
  const kept = () =>
    ipc.calls.filter((one) => one.cmd === "plugin_secret_set").map((one) => one.args);
  const written = () => screen.findByLabelText("GitHub token") as Promise<HTMLInputElement>;
  const press = (name: string) => userEvent.click(screen.getByRole("button", { name }));

  beforeEach(() => {
    ipc.held = { token: false, into: null };
    ipc.lists = ["01HQWORK"];
    ipc.refuses = false;
  });

  it("hides what is written, says where it goes, and keeps it only when told to", async () => {
    const { saved } = shown();
    const box = await written();
    expect(box.type).toBe("password");
    expect(box.autocomplete).toBe("off");
    expect(screen.getByText(fill("pluginSecretWhy", "Kanban", "api.github.com"))).toBeTruthy();

    await userEvent.type(box, TOKEN);
    fireEvent.blur(box);
    expect(kept()).toEqual([]);
    await press(t("saveIt"));
    await waitFor(() => expect(saved).toHaveBeenCalledTimes(1));
    expect(kept()).toEqual([{ id: "kanban-board", setting: "token", value: TOKEN }]);
    expect(sets()).toEqual([]);
  });

  it("says there is one and never draws it again", async () => {
    const { container } = shown();
    await userEvent.type(await written(), `${TOKEN}{Enter}`);
    expect(await screen.findByText(t("pluginSecretSaved"))).toBeTruthy();
    expect(screen.queryByLabelText("GitHub token")).toBeNull();

    await press(`${t("pluginSecretChange")}: GitHub token`);
    expect((await written()).value).toBe("");
    expect(container.innerHTML).not.toContain(TOKEN);
    await press(t("cancel"));
    expect(screen.getByText(t("pluginSecretSaved"))).toBeTruthy();
    expect(kept()).toHaveLength(1);
  });

  it("lets go of it", async () => {
    ipc.held = { token: true, into: null };
    shown();
    await userEvent.click(
      await screen.findByRole("button", { name: `${t("remove")}: GitHub token` }),
    );
    expect(await written()).toBeTruthy();
    expect(kept()).toEqual([{ id: "kanban-board", setting: "token", value: null }]);
  });

  it("leaves what was written when the system would not keep it", async () => {
    ipc.refuses = true;
    const { failed } = shown();
    await userEvent.type(await written(), `${TOKEN}{Enter}`);
    await waitFor(() => expect(failed).toHaveBeenCalledWith({ code: "pluginSecretUnkept" }));
    expect((await written()).value).toBe(TOKEN);
  });

  it("asks again when an update sends the secret to another host with the window open", async () => {
    ipc.held = { token: true, into: null };
    const at = (host: string) => {
      const one = { ...plugin(["settings.own"]) };
      const token: PluginSetting = { id: "token", kind: "secret", title: "GitHub token", host };
      one.contributes = { ...one.contributes, settings: [token] };
      return (
        <PluginSettings
          plugin={one}
          places={places}
          working={false}
          onReady={ready}
          onSaved={vi.fn()}
          onFailed={vi.fn()}
        />
      );
    };
    const ready = vi.fn();
    const { rerender } = render(at("api.one.com"));
    expect(await screen.findByText(t("pluginSecretSaved"))).toBeTruthy();
    ipc.held = { token: false, into: null };
    rerender(at("api.two.com"));
    expect(await written()).toBeTruthy();
    expect(screen.queryByText(t("pluginSecretSaved"))).toBeNull();
    fireEvent.change(await written(), { target: { value: TOKEN } });
    rerender(at("api.three.com"));
    expect(((await written()) as HTMLInputElement).value).toBe("");
  });

  it("sends a key too long whole, for Rust to refuse, and never cut", async () => {
    shown();
    const long = "k".repeat(4_300);
    fireEvent.change(await written(), { target: { value: long } });
    expect((await written()).maxLength).toBe(-1);
    await press(t("saveIt"));
    expect(kept()[0].value).toBe(long);
  });

  it("offers only the lists the plugin reaches, and none as null", async () => {
    shown();
    const into = await screen.findByRole("combobox", { name: "Make the tasks in" });
    await waitFor(() =>
      expect([...into.querySelectorAll("option")].map((one) => one.textContent)).toEqual([
        t("pluginSettingListNone"),
        "Work",
      ]),
    );
    await userEvent.selectOptions(into, "01HQWORK");
    await waitFor(() =>
      expect(sets()).toEqual([{ id: "kanban-board", setting: "into", value: "01HQWORK" }]),
    );
  });

  it("says where a password may go only beside a text the plugin reads", async () => {
    const text: PluginSetting = { id: "label", kind: "text", title: "Label", default: "" };
    const { unmount } = shown();
    await written();
    expect(screen.queryByText(fill("pluginSettingsTheirsKeys", "Kanban"))).toBeNull();
    unmount();
    shown([text, ...theirs]);
    expect(await screen.findByText(fill("pluginSettingsTheirsKeys", "Kanban"))).toBeTruthy();
    expect(screen.queryByText(fill("pluginSettingsTheirs", "Kanban"))).toBeNull();
  });
});
