import { act, cleanup, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { PluginSetting } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Asked, Card, Kept, Row } from "../api/pluginKeeping";
import type { OpenPlugin } from "../api/pluginOpened";
import { adopt, fill, t } from "../locales";
import { refusedAs } from "../plugins/keeping";
import PluginWindow from "../plugins/PluginWindow";
import { asksSure } from "../sure";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  kept: null as unknown,
  looked: null as unknown,
  slow: null as Promise<unknown> | null,
  places: { lists: [], folders: [] } as unknown,
  held: {} as Record<string, unknown>,
  refuse: null as string | null,
  told: new Map<string, (said?: unknown) => void>(),
  closing: null as (() => Promise<void> | void) | null,
  slowSetting: null as Promise<unknown> | null,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === ipc.refuse) return Promise.reject({ code: "notOffered", name: "docs.read" });
    if (cmd === "plugin_kept" && ipc.slow) {
      const { slow } = ipc;
      ipc.slow = null;
      return slow;
    }
    if (cmd === "plugin_kept") return Promise.resolve(structuredClone(ipc.kept));
    if (cmd === "plugin_look_own") return Promise.resolve(ipc.looked);
    if (cmd === "plugin_places") return Promise.resolve(ipc.places);
    if (cmd === "plugin_setting_set") return ipc.slowSetting ?? Promise.resolve(ipc.held);
    if (cmd === "plugin_settings") return Promise.resolve(ipc.held);
    if (cmd === "plugin_linked_approved" || cmd === "plugin_folders_kept")
      return Promise.resolve([]);
    return Promise.resolve(null);
  },
}));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (word: string, then: (said?: unknown) => void) => {
    ipc.told.set(word, then);
    return Promise.resolve(() => ipc.told.delete(word));
  },
  emit: () => Promise.resolve(),
}));
vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    isMaximized: () => Promise.resolve(false),
    onResized: () => Promise.resolve(() => {}),
    onCloseRequested: (then: () => Promise<void> | void) => {
      ipc.closing = then;
      return Promise.resolve(() => {});
    },
    close: vi.fn(),
    minimize: vi.fn(),
    toggleMaximize: vi.fn(),
    startDragging: vi.fn(),
  }),
}));

const asking = (id: string, over: Partial<Asked> = {}): Asked => {
  const made: Omit<Asked, "key"> = {
    id,
    required: false,
    class: "minimal",
    changesTisty: false,
    reach: "everything",
    chosen: null,
    within: null,
    why: null,
    ...over,
  };
  return { key: `${made.id} ${JSON.stringify(made.reach)}`, ...made };
};

const newer = (asks: Asked[]): Card => ({
  kind: "card",
  print: "print-1.1.0",
  id: "brainsty",
  name: "Cerebro",
  version: "1.1.0",
  description: "",
  author: "Tisty",
  provenance: "reviewedToChangeTisty",
  official: true,
  required: asks.filter((one) => one.required),
  optional: asks.filter((one) => !one.required),
  withheld: [],
  warnedRequired: null,
  linked: [],
  documents: [],
  replaces: "1.0.0",
});

const row = (over: Partial<Row> = {}): Row => ({
  id: "acme.tidy",
  name: "Tidy Helper",
  version: "1.2.0",
  provenance: "loose",
  official: false,
  standing: "ready",
  why: null,
  about: null,
  repository: null,
  failed: false,
  stopped: false,
  granted: [],
  off: [],
  ...over,
});

const called = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const mount = async (kept: Row, more: Partial<Kept> = {}) => {
  ipc.kept = { row: kept, paused: null, package: null, ...more } satisfies Kept;
  render(<PluginWindow id={kept.id} />);
  await waitFor(() => expect(document.querySelector("[data-plugin]")).toBeTruthy());
};

const plugin = (id: string) => {
  const found = document.querySelector<HTMLElement>(`[data-plugin="${id}"]`);
  if (!found) throw new Error(`no window for ${id}`);
  return within(found);
};

const note = () => document.querySelector("[data-note]")?.textContent;

let sure: string[] = [];
let yes = true;

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
  ipc.places = { lists: [], folders: [] };
  ipc.held = {};
  ipc.refuse = null;
  ipc.slow = null;
  ipc.told.clear();
  ipc.closing = null;
  ipc.slowSetting = null;
  sure = [];
  yes = true;
  asksSure((said) => {
    sure.push(said);
    return Promise.resolve(yes);
  });
});

afterEach(() => {
  asksSure(null);
  adopt("en");
});

const opened: OpenPlugin = {
  id: "acme.tidy",
  name: "Tidy Helper",
  granted: ["settings.own"],
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [],
    settings: [{ id: "compact", kind: "toggle", title: "Compact", default: false }],
  },
  locales: { es: { name: "Ordenador" } },
};

describe("a plugin the person turned off, in its settings", () => {
  it("is not said to be on, and is turned on from there", async () => {
    await mount(row({ turnedOff: true }));

    expect(screen.queryByText(new RegExp(t("pluginStandingReady")))).toBeNull();
    expect(screen.getByRole("status").textContent).toContain(t("pluginTurnedOffWhy"));
    await userEvent.click(screen.getByRole("button", { name: t("pluginTurnOn") }));

    expect(called("plugin_turn_on")).toHaveLength(1);
  });
});

describe("the permission a plugin's window opens at", () => {
  const runs = asking("processes.run", { class: "critical" });
  const marked = () => document.querySelector<HTMLElement>("[data-pointed]");
  const open = async (permission: string | null, over: Partial<Row> = {}) => {
    ipc.kept = {
      row: row({ off: [asking("docs.read"), runs], ...over }),
      paused: null,
      package: null,
    };
    render(<PluginWindow id="acme.tidy" permission={permission} />);
    await waitFor(() => expect(document.querySelector("[data-plugin]")).toBeTruthy());
  };

  it("marks its row and puts the focus on its switch", async () => {
    await open("processes.run");

    await waitFor(() => expect(marked()?.dataset.permission).toBe("processes.run"));
    const knob = screen.getByRole("switch", { name: "Run programs on this computer" });
    await waitFor(() => expect(document.activeElement).toBe(knob));
    expect(called("plugin_grant")).toEqual([]);
  });

  it("waits for the plugin's own settings, which push the row down", async () => {
    ipc.kept = { row: row({ off: [runs] }), paused: null, package: opened };
    const seen = vi.spyOn(Element.prototype, "scrollIntoView").mockImplementation(() => {
      expect(document.querySelector("[data-settings]")).toBeTruthy();
    });
    render(<PluginWindow id="acme.tidy" permission="processes.run" />);

    await waitFor(() => expect(seen).toHaveBeenCalledTimes(1));
    seen.mockRestore();
  });

  it("takes the mark away when it is opened again from the page", async () => {
    await open("processes.run");
    await waitFor(() => expect(marked()).toBeTruthy());

    act(() => ipc.told.get("pluginPermission")?.({ payload: null }));

    await waitFor(() => expect(marked()).toBeNull());
  });

  it("marks none when it is opened from the page, or for one already given", async () => {
    await open(null);
    expect(marked()).toBeNull();
    cleanup();

    await open("processes.run", { granted: [runs], off: [] });
    expect(marked()).toBeNull();
  });

  it("moves the mark when the window was open already", async () => {
    await open("processes.run");

    act(() => ipc.told.get("pluginPermission")?.({ payload: "docs.read" }));

    await waitFor(() => expect(marked()?.dataset.permission).toBe("docs.read"));
    expect(marked()?.contains(document.activeElement)).toBe(true);
  });
});

describe("a plugin's own window", () => {
  it("says its name, its version, where it comes from and how it stands", async () => {
    await mount(row());

    const mine = plugin("acme.tidy");
    expect(screen.getAllByText("Tidy Helper"), "only in its title bar").toHaveLength(1);
    expect(mine.getByText("Version 1.2.0 · Nobody reviewed this plugin · On")).toBeTruthy();
    expect(called("plugin_kept")[0].args).toEqual({ id: "acme.tidy" });
  });

  it("says an official comes from Tisty and not who reviewed it", async () => {
    await mount(row({ id: "brainsty", official: true, provenance: "reviewed" }));

    expect(plugin("brainsty").getByText(new RegExp(t("pluginOfficial")))).toBeTruthy();
    expect(plugin("brainsty").queryByText(t("pluginFromReviewed"))).toBeNull();
  });

  it("says why it asks for what was left off, and for what its new version asks, in the language Tisty speaks", async () => {
    adopt("es");
    const off = asking("tasks.read", { why: "To list.", whys: { es: "Para listarlas." } });
    const asks = [asking("links.read", { why: "To map.", whys: { es: "Para el mapa." } })];
    ipc.looked = newer(asks);
    await mount(row({ off: [off] }), { paused: { id: "acme.tidy", version: "1.3.0" } });

    expect(document.querySelector("[data-why] q")?.textContent).toBe("Para listarlas.");
    await userEvent.click(screen.getByRole("button", { name: t("pluginPausedLook") }));
    const said = [...document.querySelectorAll("[role=dialog] [data-why] q")];
    expect(said.map((one) => one.textContent)).toEqual(["Para el mapa."]);
  });

  it("waits and says why when Tisty cannot back what it is, and claims nothing of who reviewed it", async () => {
    await mount(row({ provenance: "reviewed", standing: "disabled", why: "unbacked" }));

    const mine = plugin("acme.tidy");
    expect(mine.getByText(t("pluginPaused"))).toBeTruthy();
    expect(mine.getByText(new RegExp(t("pluginNoUnbacked").slice(0, 60)))).toBeTruthy();
    expect(mine.queryByText(t("pluginFromReviewed"))).toBeNull();
    expect(mine.queryByText(t("pluginStandingReady"))).toBeNull();
    expect(mine.getByRole("button", { name: t("pluginRemove") })).toBeTruthy();
  });

  it("is drawn by Tisty alone, in its own colours and with no frame of the plugin", async () => {
    await mount(row(), { package: opened });

    expect(document.querySelector("main")?.classList.contains("tisty-own")).toBe(true);
    expect(document.querySelector("iframe")).toBeNull();
  });

  it.each([
    ["off", { standing: "off" }],
    ["stopped", { stopped: true }],
    ["short", { standing: "short" }],
  ] as [string, Partial<Row>][])("shows the settings of a plugin that is %s", async (_, over) => {
    ipc.held = { compact: true };
    await mount(row(over), { package: opened });

    const knob = await screen.findByRole("switch", { name: "Compact" });
    expect(knob.getAttribute("aria-checked")).toBe("true");
    await userEvent.click(knob);
    await waitFor(() => expect(called("plugin_setting_set")).toHaveLength(1));
    expect(called("plugin_setting_set")[0].args).toEqual({
      id: "acme.tidy",
      setting: "compact",
      value: false,
    });
  });

  describe("closed with a setting half typed", () => {
    const typing = async () => {
      ipc.held = { label: "one" };
      const settings: PluginSetting[] = [
        { id: "label", kind: "text", title: "Label", default: "" },
      ];
      await mount(row(), {
        package: { ...opened, contributes: { ...opened.contributes, settings } },
      });
      return screen.findByRole("textbox", { name: "Label" });
    };
    const close = () => act(async () => void (await ipc.closing?.()));

    it("keeps it, as leaving the field does", async () => {
      await userEvent.type(await typing(), " two");
      expect(called("plugin_setting_set")).toEqual([]);

      await close();

      expect(called("plugin_setting_set").map((one) => one.args)).toEqual([
        { id: "acme.tidy", setting: "label", value: "one two" },
      ]);
    });

    it("waits until Rust has it, since it takes a setting only from a window still open", async () => {
      let kept = () => {};
      ipc.slowSetting = new Promise((done) => {
        kept = () => done(ipc.held);
      });
      await userEvent.type(await typing(), " two");
      let closed = false;
      void Promise.resolve(ipc.closing?.()).then(() => {
        closed = true;
      });
      await act(() => new Promise<void>((done) => setTimeout(done, 20)));
      const before = closed;
      kept();
      await waitFor(() => expect(closed).toBe(true));

      expect(before).toBe(false);
    });

    it("sends nothing when nothing changed", async () => {
      await userEvent.click(await typing());

      await close();

      expect(called("plugin_setting_set")).toEqual([]);
    });
  });

  it("opens without the settings of a package it cannot read, and still lets it be removed", async () => {
    await mount(row({ standing: "disabled", why: "tistyOther", about: ">=9.0.0" }));

    const mine = plugin("acme.tidy");
    expect(mine.getByRole("status").textContent).toContain(refusedAs("tistyOther", ">=9.0.0"));
    expect(called("plugin_settings")).toEqual([]);
    expect(mine.getByRole("button", { name: t("pluginRemove") })).toBeTruthy();
  });

  it("goes by its name in the language spoken", async () => {
    adopt("es");
    await mount(row(), { package: opened });

    await userEvent.click(plugin("acme.tidy").getByRole("button", { name: t("pluginRemove") }));

    await waitFor(() => expect(called("plugin_remove")).toHaveLength(1));
    expect(sure).toEqual([fill("pluginRemoveSure", "Ordenador")]);
  });

  it("looks again when another window changed a plugin", async () => {
    await mount(row());
    ipc.kept = { row: row({ standing: "off" }), paused: null, package: null } satisfies Kept;

    ipc.told.get("pluginsChanged")?.();

    expect(await screen.findByText(t("pluginStandingOff"))).toBeTruthy();
  });

  it("looks again when the person comes back to it", async () => {
    await mount(row());
    ipc.kept = { row: row({ stopped: true }), paused: null, package: null } satisfies Kept;

    window.dispatchEvent(new Event("focus"));

    expect(await screen.findByRole("button", { name: t("pluginTurnOn") })).toBeTruthy();
  });

  it("keeps the last answer when an older look comes back after it", async () => {
    const before = row({ granted: [asking("docs.read", { class: "medium" })] });
    await mount(before);
    let late: (kept: Kept) => void = () => {};
    ipc.slow = new Promise<Kept>((done) => {
      late = done;
    });
    window.dispatchEvent(new Event("focus"));
    ipc.kept = {
      row: row({ off: [asking("docs.read", { class: "medium" })] }),
      paused: null,
      package: null,
    } satisfies Kept;

    const knob = () => plugin("acme.tidy").getByRole("switch", { name: "Read your documents" });
    await userEvent.click(knob());
    await waitFor(() => expect(knob().getAttribute("aria-checked")).toBe("false"));
    await act(async () => late({ row: before, paused: null, package: null }));

    expect(knob().getAttribute("aria-checked")).toBe("false");
  });

  it("says why a change was refused and leaves things as they are", async () => {
    ipc.refuse = "plugin_grant";
    await mount(row({ granted: [asking("docs.read", { class: "medium" })] }));

    await userEvent.click(plugin("acme.tidy").getByRole("switch", { name: "Read your documents" }));

    const said = await screen.findByRole("alert");
    expect(said.textContent).toBe(refusedAs("notOffered", "docs.read"));
    expect(
      plugin("acme.tidy")
        .getByRole("switch", { name: "Read your documents" })
        .getAttribute("aria-checked"),
    ).toBe("true");
  });

  it("offers to turn on again a plugin Tisty stopped", async () => {
    await mount(row({ stopped: true }));

    const stopped = plugin("acme.tidy");
    expect(stopped.getByRole("status").textContent).toContain(t("pluginStopped"));
    expect(stopped.getByRole("status").textContent).toContain(t("pluginStoppedWhy"));
    expect(stopped.getByRole("button", { name: t("pluginTurnOn") })).toBeTruthy();
  });

  it.each([
    ["security", "pluginWithdrawnSecurity"],
    ["terms", "pluginWithdrawnTerms"],
  ] as const)(
    "says why the directory withdrew one for %s and lets it be turned on",
    async (reason, word) => {
      await mount(row({ withdrawn: { reason, why: "It sent your titles away." } }));

      const paused = plugin("acme.tidy");
      expect(paused.getByRole("status").textContent).toBe(
        `${t("pluginPaused")} · ${fill(word, "It sent your titles away.")}`,
      );
      await userEvent.click(paused.getByRole("button", { name: t("pluginTurnOn") }));
      await waitFor(() => expect(called("plugin_turn_on")[0].args).toEqual({ id: "acme.tidy" }));
    },
  );

  it("shows no stopped status or turn on button for a plugin that runs", async () => {
    await mount(row({ stopped: false }));

    const running = plugin("acme.tidy");
    expect(running.queryByText(t("pluginStopped"))).toBeNull();
    expect(running.queryByRole("button", { name: t("pluginTurnOn") })).toBeNull();
  });

  it("turns a stopped plugin on again, asks for the open list and says so", async () => {
    await mount(row({ stopped: true }));

    await userEvent.click(plugin("acme.tidy").getByRole("button", { name: t("pluginTurnOn") }));

    await waitFor(() => expect(called("plugin_turn_on")).toHaveLength(1));
    expect(called("plugin_turn_on")[0].args).toEqual({ id: "acme.tidy" });
    await waitFor(() => expect(note()).toBe(fill("pluginTurnedOn", "Tidy Helper")));
  });

  it.each(["off", "disabled"] as const)(
    "offers no turn on again to a stopped plugin that is %s",
    async (standing) => {
      await mount(row({ stopped: true, standing }));

      const mine = plugin("acme.tidy");
      expect(mine.queryByRole("button", { name: t("pluginTurnOn") })).toBeNull();
      expect(mine.queryByText(t("pluginStopped"))).toBeNull();
    },
  );

  it("offers back an official that a failed start left out", async () => {
    await mount(row({ id: "brainsty", official: true, provenance: "reviewed", failed: true }));

    await userEvent.click(plugin("brainsty").getByRole("button", { name: t("pluginTurnOn") }));

    await waitFor(() => expect(called("plugins_resume")).toHaveLength(1));
    expect(called("plugin_turn_on")).toEqual([]);
  });

  it("shows the why of a permission the plugin left off, as its author's words", async () => {
    const off = asking("docs.read", { class: "medium", why: "To read <b>notes</b>." });
    await mount(row({ off: [off], granted: [asking("tasks.read")] }));

    const whys = document.querySelectorAll("[data-why]");
    expect(whys).toHaveLength(1);
    expect(whys[0].textContent).toBe(`${t("pluginWhySaid")} To read <b>notes</b>.`);
    expect(document.querySelector("[data-why] b")).toBeNull();
  });

  it("shows the why of the permission in the dialog that allows it", async () => {
    const off = asking("processes.run", { class: "critical", why: "To run your build." });
    await mount(row({ off: [off] }));

    await userEvent.click(
      plugin("acme.tidy").getByRole("switch", { name: "Run programs on this computer" }),
    );

    const dialog = await screen.findByRole("dialog");
    expect(within(dialog).getByText("To run your build.").tagName).toBe("Q");
    expect(within(dialog).getByText(t("pluginWhySaid"), { exact: false })).toBeTruthy();
  });

  it("asks before removing and removes on yes", async () => {
    await mount(row());

    await userEvent.click(plugin("acme.tidy").getByRole("button", { name: t("pluginRemove") }));

    await waitFor(() => expect(called("plugin_remove")).toHaveLength(1));
    expect(sure).toEqual([fill("pluginRemoveSure", "Tidy Helper")]);
    expect(called("plugin_remove")[0].args).toEqual({ id: "acme.tidy" });
    await waitFor(() => expect(note()).toBe(fill("pluginRemoved", "Tidy Helper")));
  });

  it("removes nothing on no", async () => {
    yes = false;
    await mount(row());

    await userEvent.click(plugin("acme.tidy").getByRole("button", { name: t("pluginRemove") }));

    await waitFor(() => expect(sure).toHaveLength(1));
    expect(called("plugin_remove")).toEqual([]);
  });

  it("asks for the warning to be read before it allows a risky optional permission of a community plugin", async () => {
    await mount(row({ off: [asking("processes.run", { class: "critical" })] }));

    await userEvent.click(
      plugin("acme.tidy").getByRole("switch", { name: "Run programs on this computer" }),
    );

    const dialog = await screen.findByRole("dialog");
    expect(called("plugin_grant")).toEqual([]);
    expect(
      within(dialog).getByRole("heading", {
        name: "Allow Tidy Helper to run programs on this computer?",
      }),
    ).toBeTruthy();
    expect(within(dialog).getByText(t("pluginWarnCritical"))).toBeTruthy();
    expect(within(dialog).getByText(t("pluginClassCritical"))).toBeTruthy();
    const allow = within(dialog).getByRole("button", { name: t("pluginAllow") });
    expect(allow.hasAttribute("disabled")).toBe(true);

    await userEvent.click(within(dialog).getByRole("checkbox", { name: t("pluginWarnRead") }));
    await userEvent.click(allow);

    await waitFor(() => expect(called("plugin_grant")).toHaveLength(1));
    expect(called("plugin_grant")[0].args).toEqual({
      id: "acme.tidy",
      permission: 'processes.run "everything"',
      on: true,
      warningRead: true,
      within: null,
    });
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("leaves the permission off when the dialog is cancelled", async () => {
    await mount(row({ off: [asking("processes.run", { class: "critical" })] }));
    await userEvent.click(
      plugin("acme.tidy").getByRole("switch", { name: "Run programs on this computer" }),
    );

    await userEvent.click(await screen.findByRole("button", { name: t("cancel") }));

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(called("plugin_grant")).toEqual([]);
  });

  it("allows a mild optional permission without a dialog", async () => {
    await mount(row({ off: [asking("docs.read", { class: "medium" })] }));

    await userEvent.click(plugin("acme.tidy").getByRole("switch", { name: "Read your documents" }));

    await waitFor(() => expect(called("plugin_grant")).toHaveLength(1));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(called("plugin_grant")[0].args).toEqual({
      id: "acme.tidy",
      permission: 'docs.read "everything"',
      on: true,
      warningRead: false,
      within: null,
    });
  });

  it("asks for a place before it allows a permission that works inside a folder", async () => {
    ipc.places = { lists: [], folders: [{ id: "F1", name: "Notes" }] };
    await mount(
      row({
        off: [
          asking("docs.write", {
            class: "medium",
            chosen: "folder",
            reach: { folder: "Notes" },
          }),
        ],
      }),
    );
    await waitFor(() => expect(called("plugin_places")).toHaveLength(1));

    await userEvent.click(
      plugin("acme.tidy").getByRole("switch", { name: "Create and change your documents" }),
    );

    const dialog = await screen.findByRole("dialog");
    const allow = within(dialog).getByRole("button", { name: t("pluginAllow") });
    expect(allow.hasAttribute("disabled")).toBe(true);
    await userEvent.selectOptions(within(dialog).getByRole("combobox"), "F1");
    await userEvent.click(allow);

    await waitFor(() => expect(called("plugin_grant")).toHaveLength(1));
    expect(called("plugin_grant")[0].args).toEqual({
      id: "acme.tidy",
      permission: 'docs.write {"folder":"Notes"}',
      on: true,
      warningRead: false,
      within: "F1",
    });
  });

  it("takes back a granted optional permission", async () => {
    await mount(row({ granted: [asking("docs.read", { class: "medium" })] }));
    const knob = plugin("acme.tidy").getByRole("switch", { name: "Read your documents" });
    expect(knob.getAttribute("aria-checked")).toBe("true");

    await userEvent.click(knob);

    await waitFor(() => expect(called("plugin_grant")).toHaveLength(1));
    expect(called("plugin_grant")[0].args).toEqual({
      id: "acme.tidy",
      permission: 'docs.read "everything"',
      on: false,
      warningRead: false,
      within: null,
    });
  });

  it("takes back a permission the plugin needs as any other", async () => {
    await mount(row({ granted: [asking("tasks.read", { required: true })] }));

    const mine = plugin("acme.tidy");
    expect(mine.getByText(t("pluginRequired"))).toBeTruthy();
    await userEvent.click(mine.getByRole("switch", { name: "Read your tasks" }));

    await waitFor(() => expect(called("plugin_grant")).toHaveLength(1));
    expect(called("plugin_grant")[0].args).toMatchObject({ on: false });
  });

  it("says which permission a plugin waits for, and only of those it needs", async () => {
    await mount(
      row({
        standing: "short",
        off: [asking("tasks.read", { required: true }), asking("docs.read")],
      }),
    );

    const mine = plugin("acme.tidy");
    expect(mine.getByRole("status").textContent).toContain(
      fill("pluginShortWhy", "Read your tasks"),
    );
    const under = (title: string) =>
      within(mine.getByRole("heading", { name: title }).nextElementSibling as HTMLElement)
        .getAllByRole("switch")
        .map((one) => one.getAttribute("aria-label"));
    expect(under(t("pluginAsksRequired"))).toEqual(["Read your tasks"]);
    expect(under(t("pluginOffered"))).toEqual(["Read your documents"]);
  });
});

describe("a plugin's own window, paused for what its new version asks", () => {
  const paused = (asks: Asked[]) => {
    ipc.looked = newer(asks);
    return mount(
      row({ id: "brainsty", name: "Cerebro", official: true, provenance: "reviewedToChangeTisty" }),
      { paused: { id: "brainsty", version: "1.1.0" } },
    );
  };
  const look = async () => {
    await userEvent.click(await screen.findByRole("button", { name: t("pluginPausedLook") }));
    return screen.findByRole("dialog");
  };

  it("opens a dialog that lists what the new version asks for", async () => {
    await paused([asking("links.read"), asking("docs.read", { class: "medium" })]);

    const dialog = await look();

    expect(within(dialog).getByText(fill("pluginUpdateNamed", "Cerebro"))).toBeTruthy();
    expect(within(dialog).getByText(new RegExp(fill("pluginVersion", "1.1.0")))).toBeTruthy();
    expect(dialog.querySelectorAll("[data-permission]")).toHaveLength(2);
    expect(dialog.querySelector('[data-permission="links.read"]')).toBeTruthy();
    expect(dialog.querySelector('[data-permission="docs.read"]')).toBeTruthy();
  });

  it("shows the why of what the new version asks for as its author's words", async () => {
    await paused([asking("links.read", { why: "To follow <b>links</b>." }), asking("docs.read")]);

    const dialog = await look();

    const whys = dialog.querySelectorAll("[data-why]");
    expect(whys).toHaveLength(1);
    expect(whys[0].textContent).toBe(`${t("pluginWhySaid")} To follow <b>links</b>.`);
    expect(whys[0].querySelector("q")).toBeTruthy();
    expect(dialog.querySelector("b")).toBeNull();
  });

  it("gives the version it showed what is required and only what the person ticked", async () => {
    const needed = asking("links.read", { required: true });
    const [wanted, left] = [asking("docs.read"), asking("tasks.read")];
    await paused([needed, wanted, left]);
    const dialog = await look();
    const ticks = within(dialog).getAllByRole<HTMLInputElement>("checkbox");
    expect(ticks.map((one) => one.checked)).toEqual([false, false]);

    await userEvent.click(ticks[0]);
    await userEvent.click(within(dialog).getByRole("button", { name: t("pluginUpdate") }));

    await waitFor(() => expect(called("plugin_update")).toHaveLength(1));
    expect(called("plugin_update")[0].args).toEqual({
      print: "print-1.1.0",
      marked: {
        taken: [needed.key, wanted.key],
        accepted: [],
        within: {},
        unverified: false,
      },
    });
  });

  it("keeps update disabled until a place is picked for what must be narrowed", async () => {
    ipc.places = { lists: [], folders: [] };
    const narrow = asking("tasks.read", {
      required: true,
      chosen: "list",
      reach: { list: "Work" },
    });
    await paused([narrow]);
    const dialog = await look();

    const go = within(dialog).getByRole("button", { name: t("pluginUpdate") });
    expect(go.hasAttribute("disabled")).toBe(true);
  });

  it("calls nothing when the dialog is cancelled", async () => {
    await paused([asking("links.read")]);
    const dialog = await look();

    await userEvent.click(within(dialog).getByRole("button", { name: t("cancel") }));

    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(called("plugin_update")).toHaveLength(0);
  });
});
