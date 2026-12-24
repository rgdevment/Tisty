import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Asked, Listed, Looked, Row } from "../api/pluginKeeping";
import type { OpenPlugin } from "../api/pluginOpened";
import { PLUGINS } from "../featureFlags";
import { adopt, fill, t } from "../locales";
import { held } from "../plugins/health";
import { openPlugins, setOpen } from "../plugins/host";
import { refusedAs } from "../plugins/keeping";
import { asksSure } from "../sure";
import Plugins from "../ui/Plugins";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  listed: null as unknown,
  looked: null as unknown,
  folder: null as string | null,
  asked: [] as unknown[],
  places: { lists: [], folders: [] } as unknown,
  away: [] as unknown,
  stopped: [] as string[],
  open: [] as unknown,
  heard: new Map<string, () => void>(),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: (word: string, then: () => void) => {
    ipc.heard.set(word, then);
    return Promise.resolve(() => ipc.heard.delete(word));
  },
  emit: () => Promise.resolve(),
}));

const flags = vi.hoisted(() => ({ community: true }));
vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  get COMMUNITY_PLUGINS() {
    return flags.community;
  },
}));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "plugins_listed") return Promise.resolve(ipc.listed);
    if (cmd === "plugin_places") return Promise.resolve(ipc.places);
    if (cmd === "plugins_away") return Promise.resolve(ipc.away);
    if (cmd === "plugin_look") return Promise.resolve(ipc.looked);
    if (cmd === "plugins_community") return Promise.resolve(ipc.stopped);
    if (cmd === "plugins_open") return Promise.resolve(ipc.open);
    return Promise.resolve(null);
  },
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: (how: unknown) => {
    ipc.asked.push(how);
    return Promise.resolve(ipc.folder);
  },
  ask: () => Promise.resolve(true),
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

const listing = (plugins: Row[], community = true): Listed => ({ community, safe: null, plugins });

const called = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const mount = async (listed: Listed) => {
  ipc.listed = listed;
  const tell = vi.fn();
  const fail = vi.fn();
  render(<Plugins tell={tell} fail={fail} />);
  if (flags.community) await screen.findByRole("switch", { name: t("pluginsCommunity") });
  await waitFor(() => expect(called("plugins_listed").length).toBeGreaterThan(0));
  return { tell, fail };
};

const plugin = (id: string) => {
  const found = document.querySelector<HTMLElement>(`[data-plugin="${id}"]`);
  if (!found) throw new Error(`no row for ${id}`);
  return within(found);
};

let sure: string[] = [];
let yes = true;

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
  ipc.looked = null;
  ipc.folder = null;
  ipc.asked = [];
  ipc.places = { lists: [], folders: [] };
  ipc.away = [];
  ipc.stopped = [];
  ipc.open = [];
  ipc.heard.clear();
  sure = [];
  yes = true;
  asksSure((said) => {
    sure.push(said);
    return Promise.resolve(yes);
  });
});

afterEach(() => {
  asksSure(null);
  setOpen(null);
  adopt("en");
});

describe("Settings > Plugins", () => {
  it("says there are none when nothing is installed", async () => {
    await mount(listing([]));

    expect(screen.getByText(t("pluginsNone"))).toBeTruthy();
  });

  it("lists each plugin with its name, how it stands and the way to configure it", async () => {
    await mount(
      listing([
        row(),
        row({ id: "tisty.mood", name: "Mood", official: true, provenance: "reviewed" }),
      ]),
    );

    for (const [id, name] of [
      ["acme.tidy", "Tidy Helper"],
      ["tisty.mood", "Mood"],
    ]) {
      const one = plugin(id);
      expect(one.getByText(name)).toBeTruthy();
      expect(one.getByText(t("pluginStandingReady"))).toBeTruthy();
      expect(one.getAllByRole("button")).toHaveLength(1);
      expect(one.queryByRole("switch")).toBeNull();
    }
  });

  it("asks for the window of the plugin the person configures", async () => {
    await mount(listing([row(), row({ id: "acme.other", name: "Other" })]));

    await userEvent.click(
      plugin("acme.other").getByRole("button", { name: fill("pluginConfigureNamed", "Other") }),
    );

    await waitFor(() => expect(called("plugin_configure")).toHaveLength(1));
    expect(called("plugin_configure")[0].args).toEqual({ id: "acme.other" });
  });

  it("marks a plugin that failed", async () => {
    await mount(listing([row({ failed: true })]));

    expect(plugin("acme.tidy").getByRole("status").textContent).toContain("Failed");
    expect(plugin("acme.tidy").getByRole("status").textContent).toContain(t("pluginFailedWhy"));
  });

  it("says why community plugins were left out, names the suspect and loads them again", async () => {
    const listed = listing([row({ standing: "safe", failed: true })]);
    const { tell } = await mount({ ...listed, safe: { suspect: "Tidy Helper" } });

    expect(screen.getByText(t("pluginsSafe"))).toBeTruthy();
    expect(screen.getByText(fill("pluginsSafeSuspect", "Tidy Helper"))).toBeTruthy();
    expect(plugin("acme.tidy").getByText(t("pluginStandingSafe"))).toBeTruthy();

    await userEvent.click(screen.getByRole("button", { name: t("pluginsResume") }));

    await waitFor(() =>
      expect(tell).toHaveBeenCalledWith({ card: "pluginsAdd", text: t("pluginsResumed") }),
    );
    expect(called("plugins_resume")).toHaveLength(1);
    expect(called("plugins_open")).toHaveLength(PLUGINS ? 1 : 0);
  });

  it("shows no notice after a start that opened", async () => {
    await mount(listing([row()]));

    expect(screen.queryByText(t("pluginsSafe"))).toBeNull();
    expect(screen.queryByRole("button", { name: t("pluginsResume") })).toBeNull();
  });

  it("says a stopped plugin is stopped because community plugins are off", async () => {
    await mount(listing([row({ standing: "off" })], false));

    expect(plugin("acme.tidy").getByText(t("pluginStandingOff"))).toBeTruthy();
  });

  it("says a plugin that does not fit this version is paused, and why", async () => {
    const disabled = row({ standing: "disabled", why: "tistyOther", about: ">=1.70.0" });
    await mount(listing([disabled]));

    const status = plugin("acme.tidy").getByRole("status");
    expect(status.textContent).toBe(
      `${t("pluginPaused")} · ${refusedAs("tistyOther", ">=1.70.0")}`,
    );
  });

  it("says a plugin made for another major version of the API is paused, and for which", async () => {
    const disabled = row({ standing: "disabled", why: "apiOther", about: "2.0.0" });
    await mount(listing([disabled]));

    const status = plugin("acme.tidy").getByRole("status");
    expect(status.textContent).toBe(`${t("pluginPaused")} · ${refusedAs("apiOther", "2.0.0")}`);
    expect(status.textContent).toContain("2.0.0");
  });

  it("opens the page of one that does not open, and says its data stays", async () => {
    const at = "https://example.com/tidy";
    await mount(
      listing([row({ standing: "disabled", why: "apiOther", about: "1.0.0", repository: at })]),
    );

    const mine = plugin("acme.tidy");
    expect(mine.getByText(t("pluginKeepsData"), { exact: false })).toBeTruthy();
    await userEvent.click(mine.getByRole("button", { name: t("pluginAuthorsPage") }));

    expect(called("open_link")).toEqual([{ cmd: "open_link", args: { url: at } }]);
  });

  it("offers no page for one that opens", async () => {
    await mount(listing([row()]));

    expect(plugin("acme.tidy").queryByRole("button", { name: t("pluginAuthorsPage") })).toBeNull();
  });

  it("says a plugin made for another system is paused and names the systems", async () => {
    const disabled = row({ standing: "disabled", why: "systemOther", about: "Windows, macOS" });
    await mount(listing([disabled]));

    const status = plugin("acme.tidy").getByRole("status");
    expect(status.textContent).toBe(
      `${t("pluginPaused")} · ${refusedAs("systemOther", "Windows, macOS")}`,
    );
  });

  it("says a plugin was stopped while the page is open, when it hears that plugins changed", async () => {
    await mount(listing([row()]));
    expect(plugin("acme.tidy").queryByText(t("pluginStopped"), { exact: false })).toBeNull();
    ipc.listed = listing([row({ stopped: true })]);
    const asked = called("plugins_listed").length;

    await act(async () => ipc.heard.get("pluginsChanged")?.());

    expect(called("plugins_listed").length).toBeGreaterThan(asked);
    await waitFor(() =>
      expect(plugin("acme.tidy").getByRole("status").textContent).toContain(t("pluginStopped")),
    );
  });

  it("turns community plugins on from the switch", async () => {
    const { tell } = await mount(listing([], false));
    const knob = screen.getByRole("switch", { name: t("pluginsCommunity") });
    expect(knob.getAttribute("aria-checked")).toBe("false");

    await userEvent.click(knob);

    await waitFor(() => expect(called("plugins_community")).toHaveLength(1));
    expect(called("plugins_community")[0].args).toEqual({ on: true });
    await waitFor(() => expect(tell).toHaveBeenCalled());
  });

  it("turns them off when they are on", async () => {
    await mount(listing([], true));

    await userEvent.click(screen.getByRole("switch", { name: t("pluginsCommunity") }));

    await waitFor(() => expect(called("plugins_community")).toHaveLength(1));
    expect(called("plugins_community")[0].args).toEqual({ on: false });
  });

  it("stops the community plugins the moment the switch turns them off", async () => {
    const contributes = { commands: [], views: [], bars: [], blocks: [] };
    const opened = (id: string): OpenPlugin => ({ id, name: id, granted: [], contributes });
    setOpen([opened("acme.tidy"), opened("tisty.mood")]);
    ipc.stopped = ["acme.tidy"];
    const stop = vi.fn();
    const other = vi.fn();
    const release = held("acme.tidy", stop);
    const releaseOther = held("tisty.mood", other);
    await mount(listing([row()], true));

    await userEvent.click(screen.getByRole("switch", { name: t("pluginsCommunity") }));

    await waitFor(() => expect(stop).toHaveBeenCalledTimes(1));
    expect(openPlugins().map((one) => one.id)).toEqual(["tisty.mood"]);
    expect(other).not.toHaveBeenCalled();
    expect(called("plugins_open")).toHaveLength(0);
    release();
    releaseOther();
  });

  it("opens the installed plugins again when the switch turns them on", async () => {
    const contributes = { commands: [], views: [], bars: [], blocks: [] };
    ipc.open = [{ id: "acme.tidy", name: "acme.tidy", granted: [], contributes }];
    await mount(listing([row()], false));

    await userEvent.click(screen.getByRole("switch", { name: t("pluginsCommunity") }));

    await waitFor(() => expect(called("plugins_open")).toHaveLength(PLUGINS ? 1 : 0));
    expect(openPlugins().map((one) => one.id)).toEqual(PLUGINS ? ["acme.tidy"] : []);
  });

  it("looks at the folder chosen and opens the install dialog for a plugin it can read", async () => {
    ipc.folder = "C:/plugins/tidy";
    ipc.looked = {
      kind: "card",
      print: "p1",
      id: "acme.tidy",
      name: "Tidy Helper",
      version: "1.0.0",
      description: "Tidies the board.",
      provenance: "loose",
      official: false,
      required: [],
      optional: [],
      withheld: [],
      warnedRequired: null,
      linked: [],
      documents: [],
    } satisfies Looked;
    await mount(listing([]));

    await userEvent.click(screen.getByRole("button", { name: t("pluginsInstall") }));

    await waitFor(() => expect(called("plugin_look")).toHaveLength(1));
    expect(called("plugin_look")[0].args).toEqual({ at: "C:/plugins/tidy" });
    expect(await screen.findByRole("dialog", { name: "Install Tidy Helper" })).toBeTruthy();
  });

  it("installs the plugin from the dialog, asks for the open list and says so", async () => {
    ipc.folder = "C:/plugins/tidy";
    ipc.looked = {
      kind: "card",
      print: "p1",
      id: "acme.tidy",
      name: "Tidy Helper",
      version: "1.0.0",
      description: "Tidies the board.",
      provenance: "loose",
      official: false,
      required: [],
      optional: [],
      withheld: [],
      warnedRequired: null,
      linked: [],
      documents: [],
    } satisfies Looked;
    const { tell } = await mount(listing([]));
    await userEvent.click(screen.getByRole("button", { name: t("pluginsInstall") }));
    const dialog = await screen.findByRole("dialog", { name: "Install Tidy Helper" });

    await userEvent.click(within(dialog).getByRole("button", { name: t("pluginInstallGo") }));

    await waitFor(() => expect(called("plugin_install")).toHaveLength(1));
    await waitFor(() => expect(called("plugins_open")).toHaveLength(PLUGINS ? 1 : 0));
    await waitFor(() =>
      expect(tell).toHaveBeenCalledWith({
        card: "plugins",
        text: fill("pluginInstalled", "Tidy Helper"),
      }),
    );
    const order = ipc.calls.map((one) => one.cmd);
    if (PLUGINS) {
      expect(order.indexOf("plugin_install")).toBeLessThan(order.indexOf("plugins_open"));
    }
  });

  // A plugin's theme never dresses what asks for a plugin's permissions: the page and its dialogs keep Tisty's colours.
  it("keeps the page, the install dialog and the permission rows inside Tisty's own colours", async () => {
    ipc.folder = "C:/plugins/tidy";
    ipc.looked = {
      kind: "card",
      print: "p1",
      id: "acme.tidy",
      name: "Tidy Helper",
      version: "1.0.0",
      description: "Tidies the board.",
      provenance: "loose",
      official: false,
      required: [asking("tasks.read")],
      optional: [],
      withheld: [],
      warnedRequired: null,
      linked: [],
      documents: [],
    } satisfies Looked;
    await mount(listing([row()]));
    const own = screen.getByTestId("plugins-own");
    expect(own.classList.contains("tisty-own")).toBe(true);
    expect(own.contains(document.querySelector('[data-plugin="acme.tidy"]'))).toBe(true);

    await userEvent.click(screen.getByRole("button", { name: t("pluginsInstall") }));

    const dialog = await screen.findByRole("dialog", { name: "Install Tidy Helper" });
    expect(dialog.closest(".tisty-own")).toBe(own);
    expect(dialog.querySelector("[data-permission]")?.closest(".tisty-own")).toBe(own);
  });

  it("looks at the .zip chosen, asking only for one file of that kind", async () => {
    ipc.folder = "C:/plugins/tidy.zip";
    ipc.looked = { kind: "refused", code: "unreadable", about: null };
    await mount(listing([]));

    await userEvent.click(screen.getByRole("button", { name: t("pluginsInstallZip") }));

    await waitFor(() => expect(called("plugin_look")).toHaveLength(1));
    expect(called("plugin_look")[0].args).toEqual({ at: "C:/plugins/tidy.zip" });
    expect(ipc.asked).toEqual([
      { multiple: false, filters: [{ name: "Zip", extensions: ["zip"] }] },
    ]);
    const dialog = await screen.findByRole("dialog", { name: t("pluginRefusedTitle") });
    expect(within(dialog).getByText(t("pluginNoUnreadable"))).toBeTruthy();
  });

  it("asks for a folder when a folder is what the person installs from", async () => {
    await mount(listing([]));

    await userEvent.click(screen.getByRole("button", { name: t("pluginsInstall") }));

    await waitFor(() => expect(ipc.asked).toEqual([{ directory: true }]));
  });

  it("looks at nothing when no .zip is chosen", async () => {
    await mount(listing([]));

    await userEvent.click(screen.getByRole("button", { name: t("pluginsInstallZip") }));

    await waitFor(() => expect(ipc.asked).toHaveLength(1));
    expect(called("plugin_look")).toEqual([]);
  });

  it("lists what is installed, with no switch and nothing to add, in a build that takes no community plugins", async () => {
    flags.community = false;
    try {
      await mount(listing([row()], false));

      await waitFor(() => expect(plugin("acme.tidy")).toBeTruthy());
      expect(screen.queryByRole("switch", { name: t("pluginsCommunity") })).toBeNull();
      expect(document.querySelector('[data-setting="pluginsAdd"]')).toBeNull();
      for (const word of ["pluginsExplore", "pluginsInstallZip", "pluginsInstall"] as const)
        expect(screen.queryByRole("button", { name: t(word) })).toBeNull();
    } finally {
      flags.community = true;
    }
  });

  it("offers nothing to install while community plugins are off, and says what to turn on", async () => {
    await mount(listing([], false));

    const said = await screen.findByText(fill("pluginsAddOff", t("pluginsCommunity")));
    expect(said.closest("[data-note]")?.getAttribute("data-note")).toBe("dep");
    for (const word of ["pluginsExplore", "pluginsInstallZip"] as const)
      expect(screen.getByRole("button", { name: t(word) }).hasAttribute("disabled")).toBe(true);
    expect(screen.queryByRole("button", { name: t("pluginsInstall") })).toBeNull();
  });

  it("puts the community first, and says nothing is missing while it is on", async () => {
    await mount(listing([]));

    const [first, second] = [t("pluginsExplore"), t("pluginsInstallZip")].map((name) =>
      screen.getByRole("button", { name }),
    );
    await waitFor(() => expect(first.hasAttribute("disabled")).toBe(false));
    expect(first.compareDocumentPosition(second)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    expect(document.querySelector("[data-note]")).toBeNull();
  });

  it("says above everything else that community plugins were left out", async () => {
    await mount({ ...listing([row({ standing: "safe" })]), safe: { suspect: null } });

    const said = await screen.findByText(t("pluginsSafe"));
    const knob = screen.getByRole("switch", { name: t("pluginsCommunity") });
    expect(said.compareDocumentPosition(knob)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
  });

  it("says why a folder was refused", async () => {
    ipc.folder = "C:/plugins/tidy";
    ipc.looked = { kind: "refused", code: "communityOff", about: null };
    await mount(listing([]));

    await userEvent.click(screen.getByRole("button", { name: t("pluginsInstall") }));

    const dialog = await screen.findByRole("dialog", { name: t("pluginRefusedTitle") });
    expect(within(dialog).getByText(t("pluginNoCommunityOff"))).toBeTruthy();
    expect(t("pluginNoCommunityOff")).toBe(
      "It is a community plugin. Turn on community plugins to install it.",
    );
    await userEvent.click(within(dialog).getByRole("button", { name: t("close") }));
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("fills the refusal with the name it was about", async () => {
    ipc.folder = "C:/plugins/tidy";
    ipc.looked = { kind: "refused", code: "alreadyInstalled", about: "acme.tidy" };
    await mount(listing([]));

    await userEvent.click(screen.getByRole("button", { name: t("pluginsInstall") }));

    expect(await screen.findByText("acme.tidy is already installed.")).toBeTruthy();
  });

  it("looks at nothing when the folder dialog is dismissed", async () => {
    ipc.folder = null;
    await mount(listing([]));

    await userEvent.click(screen.getByRole("button", { name: t("pluginsInstall") }));

    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(called("plugin_look")).toEqual([]);
  });

  it("lists the official plugins that were removed", async () => {
    ipc.away = [{ id: "brainsty", name: "Cerebro" }];

    await mount(listing([]));

    await screen.findByText(t("pluginsAway"));
    expect(screen.getByText("Cerebro")).toBeTruthy();
    expect(screen.getByRole("button", { name: t("pluginRestore") })).toBeTruthy();
  });

  it("hides the removed officials list when none was removed", async () => {
    await mount(listing([]));

    expect(screen.queryByText(t("pluginsAway"))).toBeNull();
    expect(screen.queryByRole("button", { name: t("pluginRestore") })).toBeNull();
  });

  it("installs a removed official again and says so", async () => {
    ipc.away = [{ id: "brainsty", name: "Cerebro" }];
    const { tell } = await mount(listing([]));
    await screen.findByText(t("pluginsAway"));

    await userEvent.click(screen.getByRole("button", { name: t("pluginRestore") }));

    await waitFor(() => expect(called("plugin_restore")).toHaveLength(1));
    expect(called("plugin_restore")[0].args).toEqual({ id: "brainsty" });
    // Back in the window without a restart; with the flag off no list is ever asked for.
    await waitFor(() => expect(called("plugins_open")).toHaveLength(PLUGINS ? 1 : 0));
    await waitFor(() =>
      expect(tell).toHaveBeenCalledWith({
        card: "plugins",
        text: fill("pluginRestored", "Cerebro"),
      }),
    );
  });
});

describe("Settings > Plugins, in the spoken language", () => {
  const open: OpenPlugin = {
    id: "acme.tidy",
    name: "Tidy Helper",
    granted: [],
    contributes: { commands: [], views: [], bars: [], blocks: [] },
    locales: { es: { name: "Ordenador" }, en: { name: "Tidy" } },
  };

  it("shows an open plugin under its name in the spoken language, then en", async () => {
    adopt("es");
    setOpen([open]);
    await mount(listing([row()]));
    expect(plugin("acme.tidy").getByText("Ordenador")).toBeTruthy();

    await act(async () => adopt("en"));
    expect(plugin("acme.tidy").getByText("Tidy")).toBeTruthy();
    expect(plugin("acme.tidy").queryByText("Ordenador")).toBeNull();

    await act(async () => adopt("fr"));
    expect(plugin("acme.tidy").getByText("Tidy")).toBeTruthy();
  });

  it("keeps the record's name for a plugin that is not open", async () => {
    adopt("es");
    setOpen([{ ...open, id: "other.one" }]);
    await mount(listing([row()]));

    expect(plugin("acme.tidy").getByText("Tidy Helper")).toBeTruthy();
    expect(plugin("acme.tidy").queryByText("Ordenador")).toBeNull();
  });
});
