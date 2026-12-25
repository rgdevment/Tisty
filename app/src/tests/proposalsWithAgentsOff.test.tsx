import { act, cleanup, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import type { Filed } from "../core";
import { fill, t } from "../locales";
import { setOpen } from "../plugins/host";
import { tellWent } from "../plugins/went";
import Docs from "../ui/Docs";

const RULE = "---\nagent: claude/rule/CLAUDE.md\n---\n# Reglas\n\nSé breve.\n";

vi.mock("../desk", async (real) => ({
  ...(await real<typeof import("../desk")>()),
  useDesk: () => ({ papersChanged: () => {} }),
  useDeskActs: () => ({ papersChanged: () => {} }),
}));

const ipc = vi.hoisted(() => ({
  card: null as unknown,
  proposed: true,
  asked: 0,
  settled: [] as string[],
}));

vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  PLUGINS: true,
}));

vi.mock("../plugins/frame", async (original) => ({
  ...(await original<typeof import("../plugins/frame")>()),
  mountPlugin: (into: HTMLElement) => {
    const frame = document.createElement("iframe");
    into.append(frame);
    const bridge = { call: () => Promise.resolve(null), stop: () => {}, stopped: false };
    return { frame, bridge, stop: () => frame.remove() };
  },
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  ask: () => Promise.resolve(true),
  save: () => Promise.resolve(null),
  open: () => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", async () => ({
  invoke: (await import("./opened")).opening(
    (cmd: string, { asked }: { asked?: { do: string } } = {}) => {
      switch (cmd) {
        case "plugin_card":
          ipc.asked += 1;
          return Promise.resolve(ipc.card);
        case "doc_read":
          return Promise.resolve(RULE);
        case "doc_backable":
          return Promise.resolve(false);
        case "capture_known":
          return Promise.resolve({ lists: [], tags: [] });
        case "read":
          return Promise.resolve({ title: "", tags: [], spans: [], offers: [] });
        case "agent_hook_look_wsl":
          return Promise.resolve([]);
        case "agent_doc":
          if (asked?.do) ipc.settled.push(asked.do);
          return Promise.resolve({
            kind: "rule",
            level: "claude",
            named: "Claude",
            name: "CLAUDE.md",
            label: "Reglas",
            code: false,
            folderOff: false,
            here: "applied",
            print: "p1",
            proposal: ipc.proposed
              ? {
                  print: "q1",
                  via: "Claude Code",
                  at: "2026-11-19T10:42:00Z",
                  stale: false,
                  unfit: null,
                  against: null,
                  signals: [],
                  lines: [{ side: "file", text: "Tests always." }],
                }
              : null,
            called: { title: "CLAUDE.md", of: { is: "mine" } },
            rivals: [],
            places: [],
            own: { about: null, fields: [], raw: null },
            missed: [],
            unasked: [],
            absent: [],
            copyTo: [],
            clipboard: false,
          });
        default:
          return Promise.resolve(null);
      }
    },
  ),
}));

vi.mock("../ui/Sheet", () => ({
  default: ({ above }: { above?: React.ReactNode }) => <div data-testid="sheet">{above}</div>,
}));

const known: Filed[] = [
  { id: "01A", file: "a3f1-0009", title: "", folder: "01C", archived: false, away: false },
];
const folder = (id: string, name: string, parent: string | null) => ({
  id,
  name,
  parent,
  icon: null,
  holds: 1,
  archived: false,
  away: false,
});
const folders = [folder("01R", "AGENTS", null), folder("01C", "Claude", "01R")];

beforeEach(() => {
  ipc.card = null;
  ipc.proposed = true;
  ipc.asked = 0;
  ipc.settled = [];
  tellWent(["agents"]);
});
afterEach(() => {
  cleanup();
  setOpen(null);
  tellWent([]);
});

const board: OpenPlugin = {
  id: "board",
  name: "Board",
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [],
    cards: [{ id: "file", title: "Files", root: "agents", entry: "card.html" }],
  },
  granted: ["ui.cards", "docs.read"],
};

const docs = () => (
  <Docs
    open="a3f1-0009"
    known={known}
    folders={folders as never}
    onKept={vi.fn()}
    onError={vi.fn()}
  />
);

describe("an agent's document with a proposal while Agents is off", () => {
  it("shows the proposal without the card, and the card without the notice once it is on", async () => {
    render(docs());
    const proposal = { name: t("agentProposalLabel") };
    expect(await screen.findByRole("region", proposal, { timeout: 3000 })).toBeTruthy();
    expect(screen.getByText(t("agentProposalsOff"))).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "Reglas" })).toBeNull();
    expect(screen.queryByLabelText(t("agentFileTitle"))).toBeNull();

    act(() => tellWent([]));
    expect(await screen.findByRole("heading", { name: "Reglas" })).toBeTruthy();
    expect(screen.getByRole("region", proposal)).toBeTruthy();
    expect(screen.queryByText(t("agentProposalsOff"))).toBeNull();
  });
});

describe("an agent's document with a proposal, whatever becomes of the plugins", () => {
  const signed = { plugin: "board", card: "file", entry: "card.html", official: false };
  const official: OpenPlugin = {
    ...board,
    id: "agents",
    name: "Agents",
    provenance: "reviewedToChangeTisty",
  };
  const states: [string, readonly "agents"[], OpenPlugin[], unknown][] = [
    ["Agents turned off or removed", ["agents"], [], null],
    ["Agents stopped, and no other plugin", [], [], null],
    [
      "Agents running, and its card",
      [],
      [official],
      { ...signed, plugin: "agents", official: true },
    ],
    ["Agents running, and Tisty chosen", [], [official], null],
    ["Agents off, and another plugin showing the folder", ["agents"], [board], signed],
    ["Agents stopped, and another plugin showing the folder", [], [board], signed],
  ];

  it.each(states)(
    "is approved and discarded by the person with %s",
    async (_, went, open, card) => {
      ipc.card = card;
      tellWent(went);
      setOpen(open);
      render(docs());
      const region = await screen.findByRole(
        "region",
        { name: t("agentProposalLabel") },
        { timeout: 3000 },
      );
      expect(region.closest("[data-card]")).toBeNull();

      await act(async () =>
        within(region)
          .getByRole("button", { name: t("agentApproveChange") })
          .click(),
      );
      await waitFor(() => expect(ipc.settled).toEqual(["approve"]));
      await act(async () =>
        within(region)
          .getByRole("button", { name: t("agentDiscardChange") })
          .click(),
      );
      await waitFor(() => expect(ipc.settled).toEqual(["approve", "discard"]));
    },
  );
});

describe("the card of another plugin over an agent's document while Agents is off", () => {
  const proposal = { name: t("agentProposalLabel") };

  it("is drawn over the document and signed, under what Tisty still shows of the proposal", async () => {
    ipc.card = { plugin: "board", card: "file", entry: "card.html", official: false };
    setOpen([board]);
    render(docs());

    expect(await screen.findByText(fill("pluginSheetBy", "Board"))).toBeTruthy();
    await waitFor(() => expect(document.querySelector("[data-card] iframe")).not.toBeNull());
    expect(screen.getByRole("region", proposal)).toBeTruthy();
  });

  it("adds nothing where no plugin gives one", async () => {
    setOpen([board]);
    render(docs());

    expect(await screen.findByRole("region", proposal, { timeout: 3000 })).toBeTruthy();
    await act(async () => undefined);
    expect(document.querySelector("[data-card]")).toBeNull();
    expect(document.querySelector("[data-card-by]")).toBeNull();
  });

  it("is drawn and signed over a document with nothing proposed, with no word of a proposal", async () => {
    ipc.proposed = false;
    ipc.card = { plugin: "board", card: "file", entry: "card.html", official: false };
    setOpen([board]);
    render(docs());

    expect(await screen.findByText(fill("pluginSheetBy", "Board"))).toBeTruthy();
    await waitFor(() => expect(document.querySelector("[data-card] iframe")).not.toBeNull());
    expect(screen.queryByRole("region", proposal)).toBeNull();
    expect(screen.queryByText(t("agentProposalsOff"))).toBeNull();
  });

  it("adds nothing at all with nothing proposed and no card to give", async () => {
    ipc.proposed = false;
    setOpen([board]);
    render(docs());

    await waitFor(() => expect(ipc.asked).toBeGreaterThan(0), { timeout: 3000 });
    await act(async () => undefined);
    expect(screen.queryByRole("region", proposal)).toBeNull();
    expect(screen.queryByText(t("agentProposalsOff"))).toBeNull();
    expect(document.querySelector("[data-card]")).toBeNull();
    expect(document.querySelector("[data-card-by]")).toBeNull();
  });
});
