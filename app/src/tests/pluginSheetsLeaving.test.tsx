import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Asked, Card, Kept, PausedUpdate, Row } from "../api/pluginKeeping";
import { adopt, fill, t } from "../locales";
import { setOpen } from "../plugins/host";
import { mayLeave, reachSaid } from "../plugins/keeping";
import PluginWindow from "../plugins/PluginWindow";
import PluginInstall from "../ui/PluginInstall";

const ipc = vi.hoisted(() => ({ kept: null as unknown, looked: null as unknown }));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    if (cmd === "plugin_kept") return Promise.resolve(ipc.kept);
    if (cmd === "plugin_look_own") return Promise.resolve(ipc.looked);
    if (cmd === "plugin_places") return Promise.resolve({ lists: [], folders: [] });
    if (cmd === "plugin_linked_approved" || cmd === "plugin_folders_kept")
      return Promise.resolve([]);
    return Promise.resolve(null);
  },
}));
vi.mock("@tauri-apps/api/event", () => ({
  listen: () => Promise.resolve(() => {}),
  emit: () => Promise.resolve(),
}));
vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    isMaximized: () => Promise.resolve(false),
    onResized: () => Promise.resolve(() => {}),
    onCloseRequested: () => Promise.resolve(() => {}),
  }),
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

const sheets = (kind = "diary", over: Partial<Asked> = {}) =>
  asking("ui.sheets-others", { class: "risky", reach: { type: kind }, ...over });
const network = (over: Partial<Asked> = {}) =>
  asking("network.fetch", { class: "risky", reach: { hosts: ["api.example.com"] }, ...over });

const leaving = () => screen.queryByText(t("pluginSheetLeaves"));

beforeEach(() => adopt("en"));
afterEach(() => {
  setOpen(null);
  adopt("en");
});

describe("mayLeave", () => {
  it("is true for a plugin that asks to open the diary or Ideas and to reach the network", () => {
    expect(mayLeave([sheets(), network()])).toBe(true);
    expect(mayLeave([network(), sheets("ideas")])).toBe(true);
  });

  it("is false for either alone, and for the sheets of its own kind, which are not the person's own", () => {
    expect(mayLeave([sheets()])).toBe(false);
    expect(mayLeave([network()])).toBe(false);
    expect(mayLeave([asking("ui.sheets", { reach: { type: "a/b" } }), network()])).toBe(false);
    expect(mayLeave([])).toBe(false);
  });
});

describe("how a kind of sheet is said", () => {
  it("names the diary and the ideas as the person knows them and any other as it is written", () => {
    expect(reachSaid(sheets("diary"))).toBe(fill("pluginReachType", t("diary")));
    expect(reachSaid(sheets("ideas"))).toBe(fill("pluginReachType", t("brainstorm")));
    expect(reachSaid(asking("ui.sheets", { reach: { type: "notebook/page" } }))).toBe(
      fill("pluginReachType", "notebook/page"),
    );
  });
});

const card = (over: Partial<Card> = {}): Card => ({
  kind: "card",
  print: "abc123",
  id: "acme.diary",
  name: "Acme Diary",
  version: "1.0.0",
  description: "A diary.",
  author: "Ana Rojas",
  provenance: "listed",
  official: false,
  required: [sheets()],
  optional: [],
  withheld: [],
  warnedRequired: null,
  linked: [],
  documents: [],
  ...over,
});

describe("the install dialog and what a sheet may send out", () => {
  const mount = (one: Card) =>
    render(<PluginInstall card={one} places={null} onClose={() => {}} onInstalled={() => {}} />);

  it("warns when it asks for both, as required", () => {
    mount(card({ required: [sheets(), network()] }));

    expect(leaving()).toBeTruthy();
  });

  it("does not warn when it asks only for the diary", () => {
    mount(card());

    expect(leaving()).toBeNull();
  });

  it("does not warn when it asks only for the network", () => {
    mount(card({ required: [network()] }));

    expect(leaving()).toBeNull();
  });

  it("warns only while the network is marked, when that is optional", async () => {
    mount(card({ optional: [network({ required: false })] }));
    expect(leaving()).toBeNull();

    const net = screen.getByRole("checkbox", { name: "Connect to the internet" });
    await userEvent.click(net);
    expect(leaving()).toBeTruthy();

    await userEvent.click(net);
    expect(leaving()).toBeNull();
  });
});

describe("the dialog of a paused update and what a sheet may send out", () => {
  const row = (granted: Asked[]): Row => ({
    id: "cerebro",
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
    granted,
    off: [],
  });

  const look = async (granted: Asked[], asks: Asked[]) => {
    const paused: PausedUpdate = { id: "cerebro", version: "1.1.0" };
    ipc.looked = card({ id: "cerebro", official: true, replaces: "1.0.0", required: asks });
    ipc.kept = { row: row(granted), paused, package: null } satisfies Kept;
    render(<PluginWindow id="cerebro" />);
    await userEvent.click(await screen.findByRole("button", { name: t("pluginPausedLook") }));
    await screen.findByRole("dialog");
  };

  it("warns when the update asks for both", async () => {
    await look([], [sheets(), network()]);

    expect(leaving()).toBeTruthy();
  });

  it("warns when the update asks for the network and the plugin already held the sheet", async () => {
    await look([sheets()], [network()]);

    expect(leaving()).toBeTruthy();
  });

  it("warns when the update asks for the sheet and the plugin already reached the network", async () => {
    await look([network()], [sheets("ideas")]);

    expect(leaving()).toBeTruthy();
  });

  it("does not warn when the plugin holds the network and the update asks for something else", async () => {
    await look([network()], [asking("links.read")]);

    await waitFor(() => expect(screen.getByRole("dialog")).toBeTruthy());
    expect(leaving()).toBeNull();
  });
});

describe("the dialog that allows a permission left off and what a sheet may send out", () => {
  const acme = (granted: Asked[], off: Asked[]): Row => ({
    id: "acme.tidy",
    name: "Tidy Helper",
    version: "1.0.0",
    provenance: "listed",
    official: false,
    standing: "ready",
    why: null,
    about: null,
    repository: null,
    failed: false,
    stopped: false,
    granted,
    off,
  });

  const turnOn = async (granted: Asked[], off: Asked[], id: string) => {
    ipc.kept = { row: acme(granted, off), paused: null, package: null } satisfies Kept;
    render(<PluginWindow id="acme.tidy" />);
    const row = await waitFor(() => {
      const found = document.querySelector<HTMLElement>('[data-plugin="acme.tidy"]');
      if (!found) throw new Error("no row");
      return found;
    });
    const place = row.querySelector<HTMLElement>(`[data-permission="${id}"]`);
    await userEvent.click(place?.querySelector('[role="switch"]') as HTMLElement);
    await screen.findByRole("dialog");
  };

  it("warns when the sheet being allowed meets a network the plugin already holds", async () => {
    await turnOn([network()], [sheets("diary", { required: false })], "ui.sheets-others");

    expect(leaving()).toBeTruthy();
  });

  it("warns when the network being allowed meets a sheet the plugin already holds", async () => {
    await turnOn([sheets("ideas")], [network({ required: false })], "network.fetch");

    expect(leaving()).toBeTruthy();
  });

  it("does not warn when the plugin holds neither of the other", async () => {
    await turnOn([], [sheets("diary", { required: false })], "ui.sheets-others");

    expect(leaving()).toBeNull();
  });
});
