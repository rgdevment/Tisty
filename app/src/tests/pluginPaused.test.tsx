import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Card, Listed, PausedUpdate, Row } from "../api/pluginKeeping";
import { adopt, fill, t } from "../locales";
import { setOpen } from "../plugins/host";
import { refusedAs } from "../plugins/keeping";
import Plugins from "../ui/Plugins";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  listed: null as unknown,
  paused: [] as unknown[],
  places: { lists: [], folders: [] } as unknown,
  looked: null as unknown,
}));

vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  COMMUNITY_PLUGINS: true,
}));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "plugins_listed") return Promise.resolve(ipc.listed);
    if (cmd === "plugins_paused") return Promise.resolve(ipc.paused);
    if (cmd === "plugin_look_own") return Promise.resolve(ipc.looked);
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

const row = (over: Partial<Row> = {}): Row => ({
  id: "brainsty",
  name: "Cerebro",
  version: "1.0.0",
  provenance: "reviewedToChangeTisty",
  official: true,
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

const update: PausedUpdate = { id: "brainsty", version: "1.1.0" };

const called = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const mount = async (rows: Row[]) => {
  const listed: Listed = { community: true, safe: null, plugins: rows };
  ipc.listed = listed;
  ipc.paused = [update];
  render(<Plugins tell={vi.fn()} fail={vi.fn()} />);
  await screen.findByRole("switch", { name: t("pluginsCommunity") });
  await waitFor(() => expect(called("plugins_paused").length).toBeGreaterThan(0));
};

const brain = () => {
  const found = document.querySelector<HTMLElement>('[data-plugin="brainsty"]');
  if (!found) throw new Error("no row for brain");
  return within(found);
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
    await mount([disabled]);

    const status = brain().getByRole("status").textContent ?? "";
    expect(status).toContain(t("pluginPaused"));
    expect(status).toContain(fill("pluginPausedWhy", "1.1.0"));
    expect(brain().queryByText(refusedAs("tistyOther", ">=9.0.0"), { exact: false })).toBeNull();
    expect(brain().queryByText(t("pluginStopped"))).toBeNull();
  });

  it("says nothing of a pause for a row that is not in the paused list", async () => {
    await mount([row(), row({ id: "other", name: "Other" })]);

    expect(brain().getByText(t("pluginPaused"), { exact: false })).toBeTruthy();
    expect(
      within(
        document.querySelector<HTMLElement>('[data-plugin="other"]') as HTMLElement,
      ).queryByText(t("pluginPaused")),
    ).toBeNull();
  });

  it("answers it in the card every plugin is installed with, with nothing new ticked for the person", async () => {
    const asked = (id: string, required: boolean) => ({
      key: id,
      id,
      required,
      class: "minimal" as const,
      changesTisty: false,
      reach: "everything" as const,
      chosen: null,
      within: null,
      why: null,
    });
    ipc.looked = {
      kind: "card",
      id: "brainsty",
      name: "Cerebro",
      version: "1.1.0",
      description: "",
      author: "Tisty",
      provenance: "reviewedToChangeTisty",
      official: true,
      replaces: "1.0.0",
      required: [asked("links.read", true)],
      optional: [asked("docs.locked", false)],
      withheld: [],
      warnedRequired: null,
      linked: [],
      documents: [],
      print: "new",
    } satisfies Card;
    await mount([row()]);

    await userEvent.click(
      brain().getByRole("button", { name: fill("pluginUpdateLookNamed", "Cerebro") }),
    );

    const dialog = within(await screen.findByRole("dialog"));
    expect(called("plugin_look_own")[0].args).toEqual({ id: "brainsty" });
    expect(dialog.getByText(t("pluginOfficial"))).toBeTruthy();
    expect(dialog.getByText(t("pluginPausedStays"))).toBeTruthy();
    const ticked = dialog.getAllByRole<HTMLInputElement>("checkbox").map((one) => one.checked);
    expect(ticked).toEqual([false]);
    expect(called("plugin_update")).toEqual([]);
  });
});
