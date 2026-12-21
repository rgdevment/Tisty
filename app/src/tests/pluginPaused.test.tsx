import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Asked, Listed, PausedUpdate, Row } from "../api/pluginKeeping";
import { PLUGINS } from "../featureFlags";
import { adopt, fill, t } from "../locales";
import { setOpen } from "../plugins/host";
import { refusedAs } from "../plugins/keeping";
import Plugins from "../ui/Plugins";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  listed: null as unknown,
  paused: [] as unknown[],
  places: { lists: [], folders: [] } as unknown,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "plugins_listed") return Promise.resolve(ipc.listed);
    if (cmd === "plugins_paused") return Promise.resolve(ipc.paused);
    if (cmd === "plugin_places") return Promise.resolve(ipc.places);
    if (cmd === "plugins_away") return Promise.resolve([]);
    if (cmd === "plugins_community") return Promise.resolve([]);
    if (cmd === "plugins_open") return Promise.resolve([]);
    return Promise.resolve(null);
  },
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: () => Promise.resolve(null),
  ask: () => Promise.resolve(true),
}));

const asking = (id: string, over: Partial<Asked> = {}): Asked => {
  const made: Omit<Asked, "key"> = {
    id,
    required: true,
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
  id: "cerebro",
  name: "Cerebro",
  version: "1.0.0",
  provenance: "reviewedToChangeTisty",
  official: true,
  standing: "ready",
  why: null,
  about: null,
  failed: false,
  stopped: false,
  granted: [],
  off: [],
  ...over,
});

const update = (asks: Asked[]): PausedUpdate => ({
  id: "cerebro",
  version: "1.1.0",
  print: "print-1.1.0",
  asks,
});

const called = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const mount = async (rows: Row[], asks: Asked[]) => {
  const listed: Listed = { community: true, safe: null, plugins: rows };
  ipc.listed = listed;
  ipc.paused = [update(asks)];
  render(<Plugins tell={vi.fn()} fail={vi.fn()} />);
  await screen.findByRole("switch", { name: t("pluginsCommunity") });
  await waitFor(() => expect(called("plugins_paused").length).toBeGreaterThan(0));
};

const cerebro = () => {
  const found = document.querySelector<HTMLElement>('[data-plugin="cerebro"]');
  if (!found) throw new Error("no row for cerebro");
  return within(found);
};

const look = async () => {
  await userEvent.click(await screen.findByRole("button", { name: t("pluginPausedLook") }));
  return screen.findByRole("dialog");
};

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
  ipc.paused = [];
  ipc.places = { lists: [], folders: [] };
});

afterEach(() => {
  setOpen(null);
  adopt("en");
});

describe("Settings > Plugins, an official paused for what its new version asks", () => {
  it("says the plugin is paused with the version, not disabled nor stopped", async () => {
    const disabled = row({
      stopped: true,
      standing: "disabled",
      why: "tistyOther",
      about: ">=9.0.0",
    });
    await mount([disabled], [asking("links.read")]);

    const status = cerebro().getByRole("status").textContent ?? "";
    expect(status).toContain(t("pluginPaused"));
    expect(status).toContain(fill("pluginPausedWhy", "1.1.0"));
    expect(cerebro().queryByText(refusedAs("tistyOther", ">=9.0.0"), { exact: false })).toBeNull();
    expect(cerebro().queryByText(t("pluginStopped"))).toBeNull();
    expect(cerebro().queryByRole("button", { name: t("pluginTurnOn") })).toBeNull();
  });

  it("says nothing of a pause for a row that is not in the paused list", async () => {
    await mount([row(), row({ id: "other", name: "Other" })], [asking("links.read")]);

    expect(screen.getAllByRole("button", { name: t("pluginPausedLook") })).toHaveLength(1);
    expect(
      within(
        document.querySelector<HTMLElement>('[data-plugin="other"]') as HTMLElement,
      ).queryByText(t("pluginPaused")),
    ).toBeNull();
  });

  it("opens a dialog that lists what the new version asks for", async () => {
    await mount([row()], [asking("links.read"), asking("docs.read", { class: "medium" })]);

    const dialog = await look();

    expect(within(dialog).getByText(fill("pluginPausedTitle", "Cerebro"))).toBeTruthy();
    expect(within(dialog).getByText(fill("pluginVersion", "1.1.0"))).toBeTruthy();
    expect(dialog.querySelectorAll("[data-permission]")).toHaveLength(2);
    expect(dialog.querySelector('[data-permission="links.read"]')).toBeTruthy();
    expect(dialog.querySelector('[data-permission="docs.read"]')).toBeTruthy();
  });

  it("shows the why of what the new version asks for as its author's words", async () => {
    await mount(
      [row()],
      [asking("links.read", { why: "To follow <b>links</b>." }), asking("docs.read")],
    );

    const dialog = await look();

    const whys = dialog.querySelectorAll("[data-why]");
    expect(whys).toHaveLength(1);
    expect(whys[0].textContent).toBe(`${t("pluginWhySaid")} To follow <b>links</b>.`);
    expect(whys[0].querySelector("q")).toBeTruthy();
    expect(dialog.querySelector("b")).toBeNull();
  });

  it("approves the version it showed and opens the plugins again", async () => {
    await mount([row()], [asking("links.read")]);
    const dialog = await look();

    await userEvent.click(within(dialog).getByRole("button", { name: t("pluginPausedAllow") }));

    await waitFor(() => expect(called("plugin_update_approve")).toHaveLength(1));
    expect(called("plugin_update_approve")[0].args).toEqual({
      id: "cerebro",
      print: "print-1.1.0",
      within: {},
    });
    await waitFor(() => expect(called("plugins_open")).toHaveLength(PLUGINS ? 1 : 0));
    const order = ipc.calls.map((one) => one.cmd);
    if (PLUGINS) {
      expect(order.indexOf("plugin_update_approve")).toBeLessThan(order.indexOf("plugins_open"));
    }
  });

  it("keeps allow disabled until a place is picked for what must be narrowed", async () => {
    ipc.places = { lists: [{ id: "L1", name: "Launch" }], folders: [] };
    const narrow = asking("tasks.read", { chosen: "list", reach: { list: "Work" } });
    await mount([row()], [asking("links.read"), narrow]);
    await waitFor(() => expect(called("plugin_places")).toHaveLength(1));
    const dialog = await look();
    const allow = within(dialog).getByRole("button", { name: t("pluginPausedAllow") });
    expect(allow.hasAttribute("disabled")).toBe(true);

    await userEvent.selectOptions(within(dialog).getByRole("combobox"), "L1");
    expect(allow.hasAttribute("disabled")).toBe(false);
    await userEvent.click(allow);

    await waitFor(() => expect(called("plugin_update_approve")).toHaveLength(1));
    expect(called("plugin_update_approve")[0].args).toEqual({
      id: "cerebro",
      print: "print-1.1.0",
      within: { [narrow.key]: "L1" },
    });
  });

  it("calls nothing when the dialog is cancelled", async () => {
    await mount([row()], [asking("links.read")]);
    const dialog = await look();

    await userEvent.click(within(dialog).getByRole("button", { name: t("cancel") }));

    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(called("plugin_update_approve")).toHaveLength(0);
    expect(called("plugins_open")).toHaveLength(0);
  });
});
