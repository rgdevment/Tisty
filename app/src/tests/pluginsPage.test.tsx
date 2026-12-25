import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Asked, Listed, Looked, Row } from "../api/pluginKeeping";
import type { OpenPlugin } from "../api/pluginOpened";
import { PLUGINS } from "../featureFlags";
import { adopt, fill, t } from "../locales";
import { held } from "../plugins/health";
import { openPlugins, setOpen } from "../plugins/host";
import { canOf, refusedAs } from "../plugins/keeping";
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
  ahead: [] as unknown,
  delivered: null as unknown,
  renewed: null as unknown,
  updating: null as unknown,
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
  PLUGINS: true,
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
    if (cmd === "plugin_look" || cmd === "plugin_look_own") return Promise.resolve(ipc.looked);
    if (cmd === "plugins_community") return Promise.resolve(ipc.stopped);
    if (cmd === "plugins_open") return Promise.resolve(ipc.open);
    if (cmd === "plugins_ahead") return Promise.resolve(ipc.ahead);
    if (cmd === "directory_install") return Promise.resolve(ipc.delivered);
    if (cmd === "directory_refresh")
      return ipc.renewed instanceof Function ? ipc.renewed() : Promise.resolve(ipc.renewed);
    if (cmd === "plugin_update" && ipc.updating) return Promise.reject(ipc.updating);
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
  ipc.ahead = [];
  ipc.delivered = null;
  ipc.updating = null;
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

  it("draws one list by name, Tisty's own among the others, each with its switch and its menu", async () => {
    const says = {
      description: "Keeps the board tidy.",
      author: "Ana Rojas",
      account: "ana-gh",
      icon: "kanban",
    };
    await mount(
      listing([
        row({ says }),
        row({ id: "acme.signed", name: "Board", provenance: "listed", says }),
        row({
          id: "ideas",
          name: "Ideas",
          official: true,
          provenance: "reviewedToChangeTisty",
          says,
        }),
      ]),
    );
    const rows = [...document.querySelectorAll<HTMLElement>("[data-plugin]")];
    expect(rows.map((one) => one.dataset.plugin)).toEqual(["acme.signed", "ideas", "acme.tidy"]);

    for (const [id, name] of [
      ["ideas", "Ideas"],
      ["acme.tidy", "Tidy Helper"],
      ["acme.signed", "Board"],
    ] as const) {
      const one = plugin(id);
      expect(one.getByText(name)).toBeTruthy();
      expect(one.getByRole("switch", { name }).getAttribute("aria-checked")).toBe("true");
      expect(one.getByRole("button", { name: fill("pluginMore", name) })).toBeTruthy();
    }
    const marks = [
      ["acme.tidy", "pluginUnverified", "pluginUnverifiedWhy"],
      ["acme.signed", "pluginVerified", "pluginVerifiedWhy"],
      ["ideas", "pluginOfficial", "pluginFromReviewedToChangeTisty"],
    ] as const;
    for (const [id, word, why] of marks) {
      const mark = plugin(id).getByText(t(word));
      expect(mark.title).toBe(t(why));
      expect(mark.querySelector("svg")).toBeTruthy();
    }
    const whose = "Keeps the board tidy. By ana-gh · goes by Ana Rojas.";
    expect(plugin("acme.signed").getByText(whose)).toBeTruthy();
    expect(plugin("ideas").getByText(t("welcomePluginIdeasWhy"))).toBeTruthy();
    expect(screen.getByText(fill("pluginsCount", "3", "3"))).toBeTruthy();
  });

  it("turns one off and on again with its switch", async () => {
    await mount(listing([row(), row({ id: "acme.off", name: "Resting", turnedOff: true })]));

    await userEvent.click(plugin("acme.tidy").getByRole("switch"));
    await waitFor(() => expect(called("plugin_turn_off")).toHaveLength(1));
    expect(called("plugin_turn_off")[0].args).toEqual({ id: "acme.tidy" });

    const resting = plugin("acme.off").getByRole("switch");
    expect(resting.getAttribute("aria-checked")).toBe("false");
    await waitFor(() => expect(resting.hasAttribute("disabled")).toBe(false));
    await userEvent.click(resting);
    await waitFor(() => expect(called("plugin_turn_on")).toHaveLength(1));
    expect(called("plugin_turn_on")[0].args).toEqual({ id: "acme.off" });
  });

  it("removes any of them from its menu, and says that one of Tisty's own can be installed again", async () => {
    const own = { official: true, provenance: "reviewedToChangeTisty" } as const;
    const { tell } = await mount(listing([row(), row({ id: "ideas", name: "Ideas", ...own })]));
    const remove = async (id: string, name: string) => {
      const more = plugin(id).getByRole("button", { name: fill("pluginMore", name) });
      await waitFor(() => expect(more.hasAttribute("disabled")).toBe(false));
      await userEvent.click(more);
      await userEvent.click(screen.getByRole("menuitem", { name: t("pluginRemove") }));
    };

    yes = false;
    await remove("ideas", "Ideas");
    await waitFor(() =>
      expect(sure).toEqual([`${fill("pluginRemoveSure", "Ideas")} ${t("pluginRemoveBack")}`]),
    );
    expect(called("plugin_remove")).toEqual([]);
    yes = true;
    await remove("ideas", "Ideas");
    await waitFor(() => expect(called("plugin_remove")).toHaveLength(1));
    await remove("acme.tidy", "Tidy Helper");
    await waitFor(() => expect(called("plugin_remove")).toHaveLength(2));
    expect(sure[sure.length - 1]).toBe(fill("pluginRemoveSure", "Tidy Helper"));
    expect(called("plugin_remove").map((one) => one.args)).toEqual([
      { id: "ideas" },
      { id: "acme.tidy" },
    ]);
    await waitFor(() =>
      expect(tell).toHaveBeenCalledWith({
        card: "plugins",
        text: fill("pluginRemoved", "Tidy Helper"),
      }),
    );
  });

  it("folds the ones turned off when there are many, and never one that stopped", async () => {
    const many = Array.from({ length: 12 }, (_, at) =>
      row({ id: `acme.n${at}`, name: `Number ${at}`, turnedOff: at > 1 }),
    );
    const broken = row({ id: "acme.broken", name: "Broken", stopped: true, turnedOff: true });
    await mount(listing([...many, broken]));

    const fold = await screen.findByRole("button", { name: fill("pluginsOff", "10") });
    expect(plugin("acme.broken").getByRole("status").textContent).toContain(t("pluginStoppedWhy"));
    expect(document.querySelector('[data-plugin="acme.n5"]')).toBeNull();

    await userEvent.click(fold);
    expect(plugin("acme.n5")).toBeTruthy();
    await userEvent.click(fold);
    expect(document.querySelector('[data-plugin="acme.n5"]')).toBeNull();
  });

  it("searches and filters the installed ones when there are many, the ones turned off too", async () => {
    const says = (categories: string[]) => ({
      description: "",
      author: "Ana",
      icon: null,
      categories,
    });
    const many = Array.from({ length: 12 }, (_, at) =>
      row({
        id: `acme.n${at}`,
        name: `Number ${at}`,
        turnedOff: at > 1,
        says: says(at === 7 ? ["writing"] : ["planning"]),
      }),
    );
    await mount(listing(many));
    const shown = () =>
      Array.from(document.querySelectorAll("[data-plugin]"), (one) =>
        one.getAttribute("data-plugin"),
      );
    const search = await screen.findByRole("searchbox", { name: t("pluginsFind") });

    await userEvent.type(search, "number 11");
    expect(shown()).toEqual(["acme.n11"]);
    await userEvent.clear(search);
    await userEvent.click(screen.getByRole("button", { name: t("pluginsEveryCategory") }));
    await userEvent.click(screen.getByRole("menuitem", { name: t("pluginCategoryWriting") }));
    expect(shown()).toEqual(["acme.n7"]);
    await userEvent.type(search, "zzz");
    expect(screen.getByText(t("explorerNone"))).toBeTruthy();
  });

  it("has nothing to search with while the installed ones are few", async () => {
    await mount(listing([row()]));

    expect(await screen.findByText("Tidy Helper")).toBeTruthy();
    expect(screen.queryByRole("searchbox")).toBeNull();
  });

  it("asks for the window of the plugin the person configures", async () => {
    await mount(listing([row(), row({ id: "acme.other", name: "Other" })]));

    await userEvent.click(
      plugin("acme.other").getByRole("button", { name: fill("pluginMore", "Other") }),
    );
    await userEvent.click(screen.getByRole("menuitem", { name: t("pluginConfigure") }));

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
    expect(plugin("acme.tidy").getByRole("switch").hasAttribute("disabled")).toBe(true);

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

  it("shows how each will stand while community plugins are off, with nothing to press", async () => {
    await mount(
      listing(
        [row({ standing: "off" }), row({ id: "b.c", standing: "off", turnedOff: true })],
        false,
      ),
    );

    const stands = ["acme.tidy", "b.c"].map((id) => plugin(id).getByRole("switch"));
    expect(stands.map((one) => one.getAttribute("aria-checked"))).toEqual(["true", "false"]);
    expect(stands.every((one) => one.hasAttribute("disabled"))).toBe(true);
    expect(screen.getByText(t("pluginsCommunityOff"))).toBeTruthy();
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

  it("says nothing of why one does not open while all of the community are off", async () => {
    const at = "https://example.com/tidy";
    const old = row({ standing: "disabled", why: "apiOther", about: "1.0.0", repository: at });
    await mount({ ...listing([old]), community: false });

    expect(plugin("acme.tidy").queryByRole("status")).toBeNull();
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
      author: "Ana Rojas",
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
      author: "Ana Rojas",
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
    await userEvent.click(await screen.findByRole("button", { name: t("pluginInstallAnyway") }));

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
      author: "Ana Rojas",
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

  it("offers to look for newer versions only where the community is closed", async () => {
    await mount(listing([row()]));
    expect(screen.queryByRole("button", { name: t("pluginsRenew") })).toBeNull();
  });

  it("lists what is installed, with no switch and nothing to add, in a build that takes no community plugins", async () => {
    flags.community = false;
    try {
      await mount(listing([row()], false));

      await waitFor(() => expect(plugin("acme.tidy")).toBeTruthy());
      expect(screen.queryByRole("switch", { name: t("pluginsCommunity") })).toBeNull();
      expect(document.querySelector("[data-adding]")).toBeNull();
      for (const word of ["pluginsExplore", "pluginsInstallZip", "pluginsInstall"] as const)
        expect(screen.queryByRole("button", { name: t(word) })).toBeNull();
    } finally {
      flags.community = true;
    }
  });

  it("offers only to explore while community plugins are off, and says so under the switch", async () => {
    await mount(listing([], false));

    expect(await screen.findByText(t("pluginsCommunityOff"))).toBeTruthy();
    expect(screen.getByRole("button", { name: t("pluginsExplore") })).toBeTruthy();
    for (const word of ["pluginsInstallZip", "pluginsInstall"] as const)
      expect(screen.queryByRole("button", { name: t(word) })).toBeNull();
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

  it("installs a removed official again from this page, in the card of any other, with community plugins off", async () => {
    ipc.away = [{ id: "brainsty", name: "Cerebro" }];
    ipc.looked = { kind: "refused", code: "reserved", about: "brainsty" } satisfies Looked;
    await mount(listing([], false));

    expect(await screen.findByText(t("pluginsMissing"))).toBeTruthy();
    await userEvent.click(
      screen.getByRole("button", { name: fill("pluginInstallTitle", "Cerebro") }),
    );

    expect(await screen.findByText(refusedAs("reserved", "brainsty"))).toBeTruthy();
    expect(called("plugin_look_own")[0].args).toEqual({ id: "brainsty" });
  });

  it("says nothing of missing ones while all of Tisty's own are installed", async () => {
    await mount(listing([]));

    expect(screen.queryByText(t("pluginsMissing"))).toBeNull();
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

  it("names one that is not open as the list does, which already says it in the spoken language", async () => {
    adopt("es");
    setOpen([{ ...open, id: "other.one" }]);
    await mount(listing([row()]));

    expect(plugin("acme.tidy").getByText("Tidy Helper")).toBeTruthy();
    expect(plugin("acme.tidy").queryByText("Ordenador")).toBeNull();
  });
});

describe("where the community is closed in this build", () => {
  const own = (over: Partial<Row> = {}) =>
    row({
      id: "ideas",
      name: "Ideas",
      official: true,
      provenance: "reviewedToChangeTisty",
      ...over,
    });
  const shelf = (over = {}) => ({
    standing: "ready",
    community: false,
    issued: 1,
    entries: [],
    paused: [],
    ...over,
  });
  const renew = () => userEvent.click(screen.getByRole("button", { name: t("pluginsRenew") }));

  beforeEach(() => {
    flags.community = false;
    ipc.renewed = shelf();
  });
  afterEach(() => {
    flags.community = true;
  });

  it("asks the network for newer versions only once the person presses, and says which there are", async () => {
    const { tell } = await mount(listing([own()], false));
    await screen.findByRole("button", { name: t("pluginsRenew") });
    expect(called("directory_refresh")).toEqual([]);
    expect(called("directory_open")).toEqual([]);

    ipc.ahead = [{ id: "ideas", version: "0.2.0", asks: false }];
    await renew();

    await waitFor(() =>
      expect(tell).toHaveBeenCalledWith({
        card: "pluginsAdd",
        text: fill("pluginsNewer", "Ideas"),
      }),
    );
    expect(called("directory_refresh")).toHaveLength(1);
    expect(await plugin("ideas").findByText(fill("pluginAhead", "0.2.0"))).toBeTruthy();
    ipc.delivered = { kind: "refused", code: "seal", about: null };
    await userEvent.click(
      plugin("ideas").getByRole("button", { name: fill("pluginUpdateNamed", "Ideas") }),
    );
    expect(called("directory_install")[0].args).toEqual({ id: "ideas" });
  });

  it.each([
    ["ready", "pluginsUpToDate"],
    ["unpublished", "pluginsUnpublished"],
    ["noDirectory", "pluginsUnpublished"],
  ] as const)(
    "with nothing newer and a list that is %s, says so and no trouble",
    async (standing, word) => {
      ipc.renewed = shelf({ standing });
      const { tell, fail } = await mount(listing([own()], false));
      await screen.findByRole("button", { name: t("pluginsRenew") });

      await renew();

      await waitFor(() => expect(tell).toHaveBeenCalledWith({ card: "pluginsAdd", text: t(word) }));
      expect(fail).not.toHaveBeenCalled();
    },
  );

  it("says it could not be reached with no network, and leaves the button to try again", async () => {
    ipc.renewed = () => Promise.reject({ code: "offline" });
    const { tell, fail } = await mount(listing([own()], false));
    await screen.findByRole("button", { name: t("pluginsRenew") });

    await renew();

    await waitFor(() =>
      expect(fail).toHaveBeenCalledWith({ card: "pluginsAdd", text: refusedAs("offline") }),
    );
    expect(tell).not.toHaveBeenCalled();
    const button = screen.getByRole("button", { name: t("pluginsRenew") }) as HTMLButtonElement;
    await waitFor(() => expect(button.disabled).toBe(false));
  });

  it("says it is looking for as long as it takes", async () => {
    let arrive = () => {};
    ipc.renewed = () =>
      new Promise((done) => {
        arrive = () => done(shelf());
      });
    await mount(listing([own()], false));
    await screen.findByRole("button", { name: t("pluginsRenew") });

    await renew();

    const button = await screen.findByRole("button", { name: t("lookingNow") });
    expect(button.getAttribute("aria-busy")).toBe("true");
    await act(async () => arrive());
    expect(await screen.findByRole("button", { name: t("pluginsRenew") })).toBeTruthy();
  });

  it("names the one the list withdrew, and opens the rest again", async () => {
    ipc.renewed = shelf({ paused: ["Ideas"] });
    const { tell } = await mount(listing([own()], false));
    await screen.findByRole("button", { name: t("pluginsRenew") });

    await renew();

    await waitFor(() => expect(tell).toHaveBeenCalled());
    expect(tell.mock.calls[0][0].text).toContain(fill("explorerPaused", "Ideas"));
    expect(called("plugins_open").length).toBeGreaterThan(0);
  });

  it("never speaks of the community, and offers no other way in", async () => {
    await mount(listing([own()], false));
    await screen.findByRole("button", { name: t("pluginsRenew") });

    for (const word of ["pluginsExplore", "pluginsInstallZip", "pluginsInstall"] as const)
      expect(screen.queryByRole("button", { name: t(word) })).toBeNull();
    expect(document.body.textContent?.toLowerCase()).not.toContain("community");
  });
});

describe("a newer version of one of the community", () => {
  const signed = (over: Partial<Row> = {}) => row({ provenance: "listed", ...over });
  const delivered = (over: Partial<Looked> = {}) => ({
    kind: "card",
    print: "p2",
    id: "acme.tidy",
    name: "Tidy Helper",
    version: "1.3.0",
    description: "Tidies the board.",
    author: "Ana Rojas",
    provenance: "listed",
    official: false,
    required: [],
    optional: [],
    withheld: [],
    warnedRequired: null,
    linked: [],
    documents: [],
    replaces: "1.2.0",
    ...over,
  });
  const press = (name: string) =>
    userEvent.click(plugin("acme.tidy").getByRole("button", { name }));
  const updating = fill("pluginUpdateNamed", "Tidy Helper");

  it("says it in its own row, and what it knows of its permissions", async () => {
    ipc.ahead = [{ id: "acme.tidy", version: "1.3.0", asks: false }];
    await mount(listing([signed(), signed({ id: "acme.board", name: "Board" })]));

    const said = await plugin("acme.tidy").findByRole("status");
    expect(said.textContent).toBe(`${fill("pluginAhead", "1.3.0")} · ${t("pluginAheadSame")}`);
    expect(plugin("acme.board").queryByRole("status")).toBeNull();
  });

  it("says nothing of its permissions when only the package can tell", async () => {
    ipc.ahead = [{ id: "acme.tidy", version: "1.3.0", asks: null }];
    await mount(listing([signed()]));

    const said = await plugin("acme.tidy").findByRole("status");
    expect(said.textContent).toBe(fill("pluginAhead", "1.3.0"));
    expect(plugin("acme.tidy").getByRole("button", { name: updating })).toBeTruthy();
  });

  it("says nothing while all of the community are off", async () => {
    ipc.ahead = [{ id: "acme.tidy", version: "1.3.0", asks: false }];
    await mount(listing([signed()], false));

    expect(plugin("acme.tidy").queryByRole("status")).toBeNull();
    expect(plugin("acme.tidy").queryByRole("button", { name: updating })).toBeNull();
  });

  it("updates one of Tisty's own from the directory with the community off", async () => {
    const own = { official: true, provenance: "reviewedToChangeTisty" } as const;
    ipc.ahead = [{ id: "acme.tidy", version: "1.3.0", asks: false }];
    ipc.delivered = delivered();
    await mount(listing([signed(own)], false));
    await plugin("acme.tidy").findByRole("status");

    await press(updating);

    await waitFor(() => expect(called("plugin_update")).toHaveLength(1));
    expect(called("directory_install")[0].args).toEqual({ id: "acme.tidy" });
    expect(called("plugin_look_own")).toEqual([]);
  });

  it("opens the dialog with what is new for one of Tisty's own too, even when it can go without it", async () => {
    const own = { official: true, provenance: "reviewedToChangeTisty" } as const;
    ipc.ahead = [{ id: "acme.tidy", version: "1.3.0", asks: null }];
    ipc.delivered = delivered({ ...own, optional: [asking("tasks.write")] });
    await mount(listing([signed(own)], false));
    await plugin("acme.tidy").findByRole("status");

    await press(updating);

    const dialog = within(await screen.findByRole("dialog", { name: updating }));
    expect(dialog.getByText(canOf("tasks.write"))).toBeTruthy();
    expect(dialog.getByText(fill("pluginUpdateCancelled", "1.2.0"))).toBeTruthy();
    expect(dialog.queryByText(t("pluginPausedStays"))).toBeNull();
    expect(called("plugin_update")).toHaveLength(0);
  });

  it("updates in one press when it asks for nothing new", async () => {
    ipc.ahead = [{ id: "acme.tidy", version: "1.3.0", asks: false }];
    ipc.delivered = delivered();
    const { tell } = await mount(listing([signed()]));
    await plugin("acme.tidy").findByRole("status");

    await press(updating);

    await waitFor(() => expect(called("plugin_update")).toHaveLength(1));
    expect(called("directory_install")[0].args).toEqual({ id: "acme.tidy" });
    expect(called("plugin_update")[0].args).toEqual({
      print: "p2",
      marked: { taken: [], accepted: [], within: {}, unverified: false },
    });
    expect(screen.queryByRole("dialog")).toBeNull();
    await waitFor(() =>
      expect(tell).toHaveBeenCalledWith({
        card: "plugins",
        text: fill("pluginUpdated", "Tidy Helper", "1.3.0"),
      }),
    );
  });

  it("shows only what is new when it asks for more, and cancelling leaves the one there was", async () => {
    ipc.ahead = [{ id: "acme.tidy", version: "1.3.0", asks: true }];
    ipc.delivered = delivered({ required: [asking("tasks.write", { required: true })] });
    await mount(listing([signed({ granted: [asking("tasks.read")] })]));
    await plugin("acme.tidy").findByRole("status");
    const look = () => press(fill("pluginUpdateLookNamed", "Tidy Helper"));

    await look();
    const dialog = within(await screen.findByRole("dialog", { name: updating }));
    expect(dialog.getByText(t("pluginUpdateNeeds"))).toBeTruthy();
    expect(dialog.getByText(canOf("tasks.write"))).toBeTruthy();
    const before = document.querySelector("[data-folded=pluginUpdateHas]");
    expect(before?.hasAttribute("open")).toBe(false);
    expect(before?.contains(dialog.getAllByText(canOf("tasks.read"))[0])).toBe(true);
    expect(dialog.getByText(fill("pluginUpdateCancelled", "1.2.0"))).toBeTruthy();
    await userEvent.click(dialog.getByRole("button", { name: t("cancel") }));
    expect(called("plugin_update")).toHaveLength(0);
    expect(called("plugin_forget")).toHaveLength(1);

    await look();
    const again = within(await screen.findByRole("dialog", { name: updating }));
    await userEvent.click(again.getByRole("button", { name: t("pluginUpdate") }));
    await waitFor(() => expect(called("plugin_update")).toHaveLength(1));
    expect(called("plugin_update")[0].args.marked).toMatchObject({
      taken: [asking("tasks.write").key],
    });
    expect(called("plugin_install")).toHaveLength(0);
  });

  it("asks once more before updating one nobody reviewed that wants more", async () => {
    ipc.folder = "C:/plugins/tidy";
    ipc.looked = delivered({
      provenance: "loose",
      optional: [asking("tasks.write")],
    });
    await mount(listing([row()]));
    await userEvent.click(screen.getByRole("button", { name: t("pluginsInstall") }));
    const dialog = within(await screen.findByRole("dialog", { name: updating }));
    expect(dialog.queryByText(t("pluginUpdateNeeds"))).toBeNull();

    await userEvent.click(dialog.getByRole("button", { name: t("pluginUpdate") }));
    expect(called("plugin_update")).toHaveLength(0);
    await userEvent.click(await screen.findByRole("button", { name: t("pluginUpdateAnyway") }));

    await waitFor(() => expect(called("plugin_update")).toHaveLength(1));
    expect(called("plugin_update")[0].args.marked).toEqual({
      taken: [],
      accepted: [],
      within: {},
      unverified: true,
    });
  });

  it("shows one from a file and waits for the yes even when it asks for nothing new", async () => {
    ipc.folder = "C:/plugins/tidy";
    ipc.looked = delivered({ provenance: "loose", name: "Weather" });
    await mount(listing([row({ granted: [asking("tasks.read")] })]));
    await userEvent.click(screen.getByRole("button", { name: t("pluginsInstall") }));

    const named = fill("pluginUpdateNamed", "Weather");
    const dialog = within(await screen.findByRole("dialog", { name: named }));
    expect(dialog.getByText(fill("pluginUpdateUnproven", "Tidy Helper"))).toBeTruthy();
    expect(dialog.queryByText(t("pluginInstallUnverified"))).toBeNull();
    expect(dialog.getByText(fill("pluginUpdateHas", "1"))).toBeTruthy();
    await userEvent.click(dialog.getByRole("button", { name: t("pluginUpdate") }));
    expect(called("plugin_update")).toHaveLength(0);
    await userEvent.click(await screen.findByRole("button", { name: t("pluginUpdateAnyway") }));

    await waitFor(() => expect(called("plugin_update")).toHaveLength(1));
    expect(called("plugin_update")[0].args.marked).toMatchObject({ taken: [], unverified: true });
  });

  it("tells a new type of document before updating, as when installing", async () => {
    ipc.ahead = [{ id: "acme.tidy", version: "1.3.0", asks: false }];
    ipc.delivered = delivered({
      documents: [{ kind: "sketch", madeBy: "plugin", agents: "nothing", attach: false }],
    });
    await mount(listing([signed()]));
    await plugin("acme.tidy").findByRole("status");

    await press(updating);

    const dialog = within(await screen.findByRole("dialog", { name: updating }));
    expect(dialog.getByText("sketch")).toBeTruthy();
    expect(called("plugin_update")).toHaveLength(0);
    await userEvent.click(dialog.getByRole("button", { name: t("pluginUpdate") }));
    await waitFor(() => expect(called("plugin_update")).toHaveLength(1));
  });

  it("says it is downloading on the button pressed", async () => {
    let arrive: (looked: unknown) => void = () => {};
    ipc.ahead = [{ id: "acme.tidy", version: "1.3.0", asks: false }];
    ipc.delivered = new Promise((done) => {
      arrive = done;
    });
    await mount(listing([signed()]));
    await plugin("acme.tidy").findByRole("status");

    await press(updating);

    const button = plugin("acme.tidy").getByRole("button", { name: t("helpPicturesBringing") });
    expect((button as HTMLButtonElement).disabled).toBe(true);
    await act(async () => arrive(delivered()));
    await waitFor(() => expect(called("plugin_update")).toHaveLength(1));
    await waitFor(() =>
      expect(plugin("acme.tidy").getByRole("button", { name: updating })).toBeTruthy(),
    );
  });

  it("says why one does not take its place, and that the one there was stays", async () => {
    ipc.ahead = [{ id: "acme.tidy", version: "1.3.0", asks: false }];
    ipc.delivered = { kind: "refused", code: "otherAuthor", about: "Leo Paz" };
    await mount(listing([signed()]));
    await plugin("acme.tidy").findByRole("status");

    await press(updating);

    const dialog = within(
      await screen.findByRole("dialog", { name: t("pluginUpdateRefusedTitle") }),
    );
    expect(dialog.getByText(refusedAs("otherAuthor", "Leo Paz"))).toBeTruthy();
    expect(dialog.getByText(fill("pluginUpdateKeeps", "1.2.0"))).toBeTruthy();
    expect(called("plugin_update")).toHaveLength(0);
  });

  it("opens again the one there was when the update fails", async () => {
    ipc.ahead = [{ id: "acme.tidy", version: "1.3.0", asks: false }];
    ipc.delivered = delivered();
    ipc.updating = { code: "unwritable" };
    const { fail } = await mount(listing([signed()]));
    await plugin("acme.tidy").findByRole("status");

    await press(updating);

    await waitFor(() =>
      expect(fail).toHaveBeenCalledWith({
        card: "plugins",
        text: refusedAs("unwritable"),
      }),
    );
    if (PLUGINS) expect(called("plugins_open").length).toBeGreaterThan(0);
  });
});
