import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { OpenPlugin } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Asked, Listed, Looked, Row } from "../api/pluginKeeping";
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
  open: null as unknown,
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
  await screen.findByRole("switch", { name: t("pluginsCommunity") });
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
  ipc.open = null;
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

  it("lists each plugin with its version and where it comes from", async () => {
    await mount(
      listing([
        row(),
        row({ id: "tisty.mood", name: "Mood", official: true, provenance: "reviewed" }),
      ]),
    );

    const loose = plugin("acme.tidy");
    expect(loose.getByText("Tidy Helper")).toBeTruthy();
    expect(loose.getByText(t("pluginFromLoose"))).toBeTruthy();
    expect(loose.getByText(/Version 1\.2\.0/)).toBeTruthy();
    const official = plugin("tisty.mood");
    expect(official.getByText(/From Tisty/)).toBeTruthy();
    expect(official.queryByText(t("pluginFromReviewed"))).toBeNull();
  });

  it("marks a plugin that failed", async () => {
    await mount(listing([row({ failed: true })]));

    expect(plugin("acme.tidy").getByRole("status").textContent).toContain("Failed");
    expect(plugin("acme.tidy").getByRole("status").textContent).toContain(t("pluginFailedWhy"));
  });

  it("offers to turn on again a plugin Tisty stopped", async () => {
    await mount(listing([row({ stopped: true })]));

    const stopped = plugin("acme.tidy");
    expect(stopped.getByRole("status").textContent).toContain(t("pluginStopped"));
    expect(stopped.getByRole("status").textContent).toContain(t("pluginStoppedWhy"));
    expect(stopped.getByRole("button", { name: t("pluginTurnOn") })).toBeTruthy();
  });

  it("shows no stopped status or turn on button for a plugin that runs", async () => {
    await mount(listing([row({ stopped: false })]));

    const running = plugin("acme.tidy");
    expect(running.queryByText(t("pluginStopped"))).toBeNull();
    expect(running.queryByRole("button", { name: t("pluginTurnOn") })).toBeNull();
  });

  it("turns a stopped plugin on again, asks for the open list and says so", async () => {
    const { tell } = await mount(listing([row({ stopped: true })]));

    await userEvent.click(plugin("acme.tidy").getByRole("button", { name: t("pluginTurnOn") }));

    await waitFor(() => expect(called("plugin_turn_on")).toHaveLength(1));
    expect(called("plugin_turn_on")[0].args).toEqual({ id: "acme.tidy" });
    if (PLUGINS) await waitFor(() => expect(called("plugins_open")).toHaveLength(1));
    await waitFor(() =>
      expect(tell).toHaveBeenCalledWith({
        card: "plugins",
        text: fill("pluginTurnedOn", "Tidy Helper"),
      }),
    );
    const order = ipc.calls.map((one) => one.cmd);
    if (PLUGINS) {
      expect(order.indexOf("plugin_turn_on")).toBeLessThan(order.indexOf("plugins_open"));
    }
  });

  it("offers no turn on again to a stopped plugin that is kept out for another reason", async () => {
    await mount(
      listing([
        row({ id: "acme.off", name: "Off One", stopped: true, standing: "off" }),
        row({ id: "acme.old", name: "Old One", stopped: true, standing: "disabled" }),
      ]),
    );

    for (const id of ["acme.off", "acme.old"]) {
      expect(plugin(id).queryByRole("button", { name: t("pluginTurnOn") })).toBeNull();
      expect(plugin(id).queryByText(t("pluginStopped"))).toBeNull();
    }
  });

  it("says why community plugins were left out, names the suspect and loads them again", async () => {
    const listed = listing([row({ standing: "safe", failed: true })]);
    const { tell } = await mount({ ...listed, safe: { suspect: "Tidy Helper" } });

    expect(screen.getByText(t("pluginsSafe"))).toBeTruthy();
    expect(screen.getByText(fill("pluginsSafeSuspect", "Tidy Helper"))).toBeTruthy();
    expect(plugin("acme.tidy").getByText(t("pluginStandingSafe"))).toBeTruthy();
    expect(plugin("acme.tidy").queryByRole("button", { name: t("pluginTurnOn") })).toBeNull();

    await userEvent.click(screen.getByRole("button", { name: t("pluginsResume") }));

    await waitFor(() =>
      expect(tell).toHaveBeenCalledWith({ card: "plugins", text: t("pluginsResumed") }),
    );
    expect(called("plugins_resume")).toHaveLength(1);
    expect(called("plugins_open")).toHaveLength(PLUGINS ? 1 : 0);
  });

  it("shows no notice after a start that opened", async () => {
    await mount(listing([row()]));

    expect(screen.queryByText(t("pluginsSafe"))).toBeNull();
    expect(screen.queryByRole("button", { name: t("pluginsResume") })).toBeNull();
  });

  it("offers back an official that a failed start left out", async () => {
    await mount(
      listing([row({ id: "brain", official: true, provenance: "reviewed", failed: true })]),
    );

    await userEvent.click(plugin("brain").getByRole("button", { name: t("pluginTurnOn") }));

    await waitFor(() => expect(called("plugins_resume")).toHaveLength(1));
    expect(called("plugin_turn_on")).toEqual([]);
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

  it("says a plugin made for another system is paused and names the systems", async () => {
    const disabled = row({ standing: "disabled", why: "systemOther", about: "Windows, macOS" });
    await mount(listing([disabled]));

    const status = plugin("acme.tidy").getByRole("status");
    expect(status.textContent).toBe(
      `${t("pluginPaused")} · ${refusedAs("systemOther", "Windows, macOS")}`,
    );
  });

  it("shows the why of a permission the plugin left off, as its author's words", async () => {
    const off = asking("docs.read", { class: "medium", why: "To read <b>notes</b>." });
    await mount(listing([row({ off: [off], granted: [asking("tasks.read")] })]));

    const whys = document.querySelectorAll("[data-why]");
    expect(whys).toHaveLength(1);
    expect(whys[0].textContent).toBe(`${t("pluginWhySaid")} To read <b>notes</b>.`);
    expect(document.querySelector("[data-why] b")).toBeNull();
  });

  it("shows the why of the permission in the dialog that allows it", async () => {
    const off = asking("processes.run", { class: "critical", why: "To run your build." });
    await mount(listing([row({ off: [off] })]));

    await userEvent.click(
      plugin("acme.tidy").getByRole("switch", { name: "Run programs on this computer" }),
    );

    const dialog = await screen.findByRole("dialog");
    expect(within(dialog).getByText("To run your build.").tagName).toBe("Q");
    expect(within(dialog).getByText(t("pluginWhySaid"), { exact: false })).toBeTruthy();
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

  it("asks before removing and removes on yes", async () => {
    const { tell } = await mount(listing([row()]));

    await userEvent.click(plugin("acme.tidy").getByRole("button", { name: t("pluginRemove") }));

    await waitFor(() => expect(called("plugin_remove")).toHaveLength(1));
    expect(sure).toEqual([fill("pluginRemoveSure", "Tidy Helper")]);
    expect(called("plugin_remove")[0].args).toEqual({ id: "acme.tidy" });
    await waitFor(() =>
      expect(tell).toHaveBeenCalledWith({
        card: "plugins",
        text: fill("pluginRemoved", "Tidy Helper"),
      }),
    );
  });

  it("takes a removed plugin out of the window at once and keeps the others", async () => {
    const contributes = { commands: [], views: [], bars: [], blocks: [] };
    const opened = (id: string): OpenPlugin => ({ id, name: id, granted: [], contributes });
    setOpen([opened("acme.tidy"), opened("acme.other")]);
    await mount(listing([row()]));

    await userEvent.click(plugin("acme.tidy").getByRole("button", { name: t("pluginRemove") }));

    await waitFor(() => expect(openPlugins().map((one) => one.id)).toEqual(["acme.other"]));
    expect(called("plugin_remove")).toHaveLength(1);
  });

  it("removes nothing on no", async () => {
    yes = false;
    await mount(listing([row()]));

    await userEvent.click(plugin("acme.tidy").getByRole("button", { name: t("pluginRemove") }));

    await waitFor(() => expect(sure).toHaveLength(1));
    expect(called("plugin_remove")).toEqual([]);
  });

  it("asks for the warning to be read before it allows a risky optional permission of a community plugin", async () => {
    await mount(listing([row({ off: [asking("processes.run", { class: "critical" })] })]));

    await userEvent.click(
      plugin("acme.tidy").getByRole("switch", { name: "Run programs on this computer" }),
    );

    const dialog = await screen.findByRole("dialog");
    expect(called("plugin_grant")).toEqual([]);
    expect(within(dialog).getByText(t("pluginWarnTitleCritical"))).toBeTruthy();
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
    await mount(listing([row({ off: [asking("processes.run", { class: "critical" })] })]));
    await userEvent.click(
      plugin("acme.tidy").getByRole("switch", { name: "Run programs on this computer" }),
    );

    await userEvent.click(await screen.findByRole("button", { name: t("cancel") }));

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(called("plugin_grant")).toEqual([]);
  });

  it("allows a mild optional permission without a dialog", async () => {
    await mount(listing([row({ off: [asking("docs.read", { class: "medium" })] })]));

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
      listing([
        row({
          off: [
            asking("docs.write", {
              class: "medium",
              chosen: "folder",
              reach: { folder: "Notes" },
            }),
          ],
        }),
      ]),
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
    await mount(listing([row({ granted: [asking("docs.read", { class: "medium" })] })]));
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

  it("asks for the open list again after a permission is turned off or on", async () => {
    await mount(
      listing([
        row({
          granted: [asking("docs.read", { class: "medium" })],
          off: [asking("tasks.read", { class: "medium" })],
        }),
      ]),
    );

    await userEvent.click(plugin("acme.tidy").getByRole("switch", { name: "Read your documents" }));
    await waitFor(() => expect(called("plugin_grant")).toHaveLength(1));
    await waitFor(() => expect(called("plugins_open")).toHaveLength(PLUGINS ? 1 : 0));

    await userEvent.click(plugin("acme.tidy").getByRole("switch", { name: "Read your tasks" }));
    await waitFor(() => expect(called("plugin_grant")).toHaveLength(2));
    await waitFor(() => expect(called("plugins_open")).toHaveLength(PLUGINS ? 2 : 0));
  });

  it("asks for the open list again after a permission is allowed from the dialog", async () => {
    await mount(listing([row({ off: [asking("processes.run", { class: "critical" })] })]));
    await userEvent.click(
      plugin("acme.tidy").getByRole("switch", { name: "Run programs on this computer" }),
    );
    const dialog = await screen.findByRole("dialog");
    await userEvent.click(within(dialog).getByRole("checkbox", { name: t("pluginWarnRead") }));
    await userEvent.click(within(dialog).getByRole("button", { name: t("pluginAllow") }));

    await waitFor(() => expect(called("plugin_grant")).toHaveLength(1));
    await waitFor(() => expect(called("plugins_open")).toHaveLength(PLUGINS ? 1 : 0));
  });

  it("takes back a permission the plugin needs as any other", async () => {
    await mount(listing([row({ granted: [asking("tasks.read", { required: true })] })]));

    const mine = plugin("acme.tidy");
    expect(mine.getByText(t("pluginRequired"))).toBeTruthy();
    await userEvent.click(mine.getByRole("switch", { name: "Read your tasks" }));

    await waitFor(() => expect(called("plugin_grant")).toHaveLength(1));
    expect(called("plugin_grant")[0].args).toMatchObject({ on: false });
  });

  it("says which permission a plugin waits for, and only of those it needs", async () => {
    await mount(
      listing([
        row({
          standing: "short",
          off: [asking("tasks.read", { required: true }), asking("docs.read")],
        }),
      ]),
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
      waiting: [],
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
      waiting: [],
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
      waiting: [],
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

  it("says why a folder was refused", async () => {
    ipc.folder = "C:/plugins/tidy";
    ipc.looked = { kind: "refused", code: "communityOff", about: null };
    await mount(listing([], false));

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
    ipc.away = [{ id: "brain", name: "Cerebro" }];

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
    ipc.away = [{ id: "brain", name: "Cerebro" }];
    const { tell } = await mount(listing([]));
    await screen.findByText(t("pluginsAway"));

    await userEvent.click(screen.getByRole("button", { name: t("pluginRestore") }));

    await waitFor(() => expect(called("plugin_restore")).toHaveLength(1));
    expect(called("plugin_restore")[0].args).toEqual({ id: "brain" });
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

  it("asks before removing with the translated name", async () => {
    adopt("es");
    setOpen([open]);
    const { tell } = await mount(listing([row()]));

    await userEvent.click(plugin("acme.tidy").getByRole("button", { name: t("pluginRemove") }));

    await waitFor(() => expect(called("plugin_remove")).toHaveLength(1));
    expect(sure).toEqual([fill("pluginRemoveSure", "Ordenador")]);
    await waitFor(() =>
      expect(tell).toHaveBeenCalledWith({
        card: "plugins",
        text: fill("pluginRemoved", "Ordenador"),
      }),
    );
  });
});
