import { readFileSync } from "node:fs";
import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AgentDoc, Place } from "../agentDocs";
import type { MountedCard } from "../api/pluginCards";
import type { OpenPlugin } from "../api/pluginOpened";
import { above } from "./above";

interface Made {
  plugin: { id: string; page: string; entry?: string; card?: unknown };
  methods: Record<string, { permission: string; run: (args: unknown) => Promise<unknown> }>;
  frame: HTMLIFrameElement;
  call: ReturnType<typeof vi.fn>;
  stop: ReturnType<typeof vi.fn>;
  stopped: (fault: boolean) => void;
  acted: () => void;
}
const made = vi.hoisted(() => [] as Made[]);
const ipc = vi.hoisted(() => ({
  calls: [] as string[],
  copied: [] as unknown[],
  refusal: null as unknown,
  card: null as unknown,
  replies: {} as Record<string, () => Promise<unknown>>,
  sent: [] as { cmd: string; args: unknown }[],
  // Rust tells each place from the home folder.
  told: (at: string) => at.replace("/home/me", "{home}"),
  hold: undefined as Promise<void> | undefined,
  held: [] as string[],
  asked: [] as {
    method: string;
    args: unknown;
    call: string;
    answer: (said: unknown) => void;
    refuse: (said: unknown) => void;
  }[],
  cancelled: [] as string[],
}));

const focused = vi.hoisted(() => new Set<() => void>());
vi.mock("../api/events", async (real) => ({
  ...(await real<typeof import("../api/events")>()),
  onFocused: async (then: () => void) => {
    focused.add(then);
    return () => void focused.delete(then);
  },
}));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: async (
    cmd: string,
    args?: { at: string; among: string[]; method: string; args: unknown; call: string },
  ) => {
    ipc.calls.push(cmd);
    ipc.sent.push({ cmd, args });
    const reply = ipc.replies[cmd];
    if (reply) return reply();
    if (cmd === "plugin_cancel") ipc.cancelled.push(args?.call ?? "");
    if (cmd === "plugin_call" && args && ipc.held.includes(args.method))
      return new Promise((answer, refuse) => {
        const { method, call } = args;
        ipc.asked.push({ method, args: args.args, call, answer, refuse });
      });
    if (cmd === "plugin_copy") {
      if (ipc.refusal) throw ipc.refusal;
      ipc.copied.push(args);
      return null;
    }
    if (cmd === "plugin_card_place")
      return args?.among.find((one) => ipc.told(one) === args.at) ?? null;
    if (cmd !== "plugin_card") return null;
    await ipc.hold;
    return ipc.card;
  },
}));
vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  PICK_UP_AND_RELAY: false,
  PHONE_JOINING: false,
}));
const desk = vi.hoisted(() => ({ papersChanged: vi.fn() }));
vi.mock("../desk", () => ({ useDesk: () => desk, useDeskActs: () => desk }));
vi.mock("../sure", () => ({ sure: () => Promise.resolve(true) }));
const asks = vi.hoisted(() => ({ answer: { answer: "done" } as unknown, order: [] as string[] }));
vi.mock("../plugins/linkedProposing", () => ({
  proposes: (_: unknown, hand: { claimToAsk(): Promise<unknown> }) => ({
    "agents.keep": {
      permission: "agents.resolve",
      run: async () => {
        if (!(await hand.claimToAsk())) throw new Error("denied");
        asks.order.push("asked");
        return asks.answer;
      },
    },
  }),
}));
vi.mock("../plugins/processAsking", () => ({
  TRY_METHOD: "agents.runHook",
  runs: (_: unknown, hand: { claimToAsk(): Promise<unknown> }) => ({
    "agents.runHook": {
      permission: "agents.hooks",
      run: async () => {
        if (!(await hand.claimToAsk())) throw new Error("denied");
        asks.order.push("tried");
        return { answer: "done" };
      },
    },
    "processes.run": { permission: "processes.run", run: async () => null },
  }),
}));
vi.mock("../plugins/frame", async (original) => ({
  ...(await original<typeof import("../plugins/frame")>()),
  mountPlugin: vi.fn(
    (
      into: HTMLElement,
      plugin: Made["plugin"],
      wiring: {
        methods: Made["methods"];
        onStopped: (fault: boolean) => void;
        onActed: () => void;
      },
    ) => {
      const frame = document.createElement("iframe");
      into.append(frame);
      const call = vi.fn().mockResolvedValue(null);
      const stop = vi.fn(() => frame.remove());
      made.push({
        plugin,
        methods: wiring.methods,
        frame,
        call,
        stop,
        acted: wiring.onActed,
        stopped: (fault) => {
          frame.remove();
          wiring.onStopped(fault);
        },
      });
      return { frame, bridge: { call, stop, stopped: false }, stop };
    },
  ),
}));

import type { PluginCardAhead } from "tisty-api";
import { AGENTS_CHANGED } from "../agentsSync";
import { adopt, fill, t } from "../locales";
import { heightOf, keepHeight } from "../plugins/cards";
import { setOpen } from "../plugins/host";
import { seeWays } from "../plugins/sheets";
import { tellWent } from "../plugins/went";
import AgentCard, { AgentButtons } from "../ui/AgentCard";
import { whenRow } from "../ui/agentFile";
import { askHookRegister } from "../ui/HookRegister";
import * as keys from "../ui/menuKeys";
import type { HookLook } from "../userHooks";

const FILE = "claude-rule.md";
const AT = "/home/me/.claude/CLAUDE.md";

const plugin = (over: Partial<OpenPlugin> = {}): OpenPlugin => ({
  id: "board",
  name: "Board",
  provenance: "listed",
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [],
    cards: [{ id: "file", title: "Files", root: "agents", entry: "card.html" }],
  },
  locales: { es: { cards: { file: "Archivos" } } },
  granted: ["ui.cards", "docs.read"],
  ...over,
});
const official = () =>
  plugin({ id: "agents", name: "Agents", provenance: "reviewedToChangeTisty" });

const mounted = (over: Partial<MountedCard> = {}): MountedCard => ({
  plugin: "board",
  card: "file",
  entry: "card.html",
  official: false,
  ...over,
});
const officials = () => mounted({ plugin: "agents", official: true });

const outside: Place = {
  assistant: "claude",
  named: "Claude",
  at: AT,
  said: { state: "outside", mine: true, gone: false },
  shared: 1,
  changed: null,
  bytes: 120,
  kept: [],
  heldBy: [],
  clash: false,
  theirs: null,
  readers: [],
  folder: "",
};

const doc = (more: Partial<AgentDoc> = {}): AgentDoc => ({
  kind: "rule",
  level: "claude",
  named: "Claude",
  name: "CLAUDE.md",
  label: "Hours",
  code: false,
  folderOff: false,
  here: "applied",
  print: "p1",
  proposal: null,
  called: { title: "Hours", of: { is: "mine" } },
  rivals: [],
  places: [outside],
  own: { about: null, fields: [], raw: null },
  missed: [],
  unasked: [],
  absent: [],
  copyTo: [],
  clipboard: false,
  ...more,
});

const hands = {
  onEdit: vi.fn(),
  onSettle: vi.fn(async () => void asks.order.push("saved")),
  onTaken: vi.fn(async () => undefined),
  onError: vi.fn(),
};

function Shown({ file = FILE, one = doc(), locked = false, editing = false }) {
  const card = { doc: one, file, id: "01R", editing, locked, ...hands };
  return (
    <>
      <AgentCard
        card={card}
        body={"---\nagent: claude/rule/CLAUDE.md\n---\n"}
        onRewrite={vi.fn()}
      />
      <AgentButtons card={card} />
    </>
  );
}

const last = () => made[made.length - 1];
const resize = (height: unknown) =>
  act(async () => void (await last().methods["card.resize"].run({ height })));
const told = (more = {}) => ({
  doc: FILE,
  locked: false,
  editing: false,
  rowsAbove: false,
  ...more,
});

beforeEach(() => {
  adopt("en");
  localStorage.clear();
  made.length = 0;
  ipc.calls = [];
  ipc.copied = [];
  ipc.refusal = null;
  ipc.hold = undefined;
  ipc.card = officials();
  ipc.held = [];
  ipc.asked = [];
  ipc.cancelled = [];
  ipc.replies = {};
  ipc.sent = [];
  asks.answer = { answer: "done" };
  asks.order = [];
  setOpen([official()]);
});
afterEach(async () => {
  cleanup();
  setOpen(null);
  await act(() => seeWays([]));
  vi.clearAllMocks();
});

const opened = async (more: Parameters<typeof Shown>[0] = {}) => {
  const view = render(<Shown {...more} />);
  await waitFor(() => expect(made).toHaveLength(1));
  return view;
};

describe("the card of a plugin over an agents document", () => {
  it("asks nothing and draws none of its own while no open plugin brings one", async () => {
    setOpen([plugin({ granted: ["docs.read"] })]);
    render(<Shown />);
    await act(async () => undefined);

    expect(ipc.calls).not.toContain("plugin_card");
    expect(document.querySelector("[data-card]")).toBeNull();
  });

  it("gives an official the rest of the card, and keeps what the document is and how it stands", async () => {
    await opened();

    expect(last().plugin).toMatchObject({ page: "card", entry: "card.html", card: told() });
    expect(screen.getByText(t("agentRule"))).toBeTruthy();
    expect(screen.getByText("Claude")).toBeTruthy();
    expect(screen.getByText(t("agentOutside"))).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Hours" })).toBeTruthy();
    expect(screen.getByRole("button", { name: t("agentEdit") })).toBeTruthy();
    expect(document.querySelector("[data-card-by]")).toBeNull();
  });

  it("keeps in Tisty's hands what waits for the person, whatever the plugin draws", async () => {
    const proposal = {
      print: "p2",
      lines: [],
      signals: [],
      by: null,
      at: null,
      against: null,
    } as unknown as AgentDoc["proposal"];
    const { container } = await opened({ one: doc({ here: "waiting", proposal }) });

    expect(screen.getByText(t("agentHereWaiting"))).toBeTruthy();
    const approve = screen.getByRole("button", { name: t("agentApproveChange") });
    const card = container.querySelector("[data-card]") as HTMLElement;
    expect(card.compareDocumentPosition(approve)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
  });

  it("still says when a hook runs, and changes it, since no call of a plugin does", async () => {
    await opened({ one: doc({ kind: "hook", name: "hours.sh" }) });
    const said = whenRow("");
    expect(screen.getByText(said.label).nextSibling?.textContent).toContain(said.value);

    act(() => screen.getByRole("button", { name: t("agentHookRunsChange") }).click());
    expect(await screen.findByRole("dialog")).toBeTruthy();
  });

  it("tells the card of the rows Tisty keeps right above, and leaves no gap between both", async () => {
    await opened({ one: doc({ kind: "hook", name: "hours.sh" }) });
    const room = last().frame.parentElement as HTMLElement;

    expect(last().plugin.card).toEqual(told({ rowsAbove: true }));
    expect(room.className).not.toContain("mt-3");
    expect(room.closest(".group\\/facts")?.firstElementChild?.tagName).toBe("DL");
  });

  it("signs any other plugin right over its card, below the rows Tisty keeps, which it never joins", async () => {
    ipc.card = mounted();
    setOpen([plugin()]);
    await opened({ one: doc({ kind: "hook", name: "hours.sh" }) });
    const room = last().frame.parentElement as HTMLElement;
    const kept = room.closest(".group\\/facts")?.firstElementChild;

    expect(last().plugin.card).toEqual(told({ rowsAbove: false }));
    expect(room.className).toContain("mt-3");
    expect(kept?.tagName).toBe("DL");
    expect(kept?.nextElementSibling?.textContent).toBe(fill("pluginSheetBy", "Board"));
    expect(kept?.nextElementSibling?.nextElementSibling).toBe(room);
  });

  it("gives any other plugin the place of the native facts, signed even while it says nothing", async () => {
    ipc.card = mounted();
    setOpen([plugin()]);
    await opened();
    const signed = screen.getByText(fill("pluginSheetBy", "Board"));
    const room = document.querySelector("[data-card]") as HTMLElement;

    expect(room.hasAttribute("data-empty")).toBe(true);
    expect(signed.className).not.toContain("hidden");
    expect(signed.compareDocumentPosition(room)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);

    await resize(60);
    expect(screen.getByText(fill("pluginSheetBy", "Board"))).toBeTruthy();
  });

  it("keeps the proposal and its buttons as Tisty's own under a card of any other plugin", async () => {
    ipc.card = mounted();
    setOpen([plugin()]);
    const proposal = {
      print: "p2",
      lines: [],
      signals: [],
      by: null,
      at: null,
      against: null,
    } as unknown as AgentDoc["proposal"];
    const { container } = await opened({ one: doc({ here: "waiting", proposal }) });

    expect(screen.getByText(t("agentHereWaiting"))).toBeTruthy();
    const card = container.querySelector("[data-card]") as HTMLElement;
    for (const name of [t("agentApproveChange"), t("agentDiscardChange")]) {
      const button = screen.getByRole("button", { name });
      expect(card.contains(button)).toBe(false);
      expect(card.compareDocumentPosition(button)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    }
  });

  it("leaves neither card nor signature when the card of any other plugin fails", async () => {
    ipc.card = mounted();
    setOpen([plugin()]);
    await opened();

    act(() => last().stopped(true));

    expect(document.querySelector("[data-card]")).toBeNull();
    expect(document.querySelector("[data-card-by]")).toBeNull();
  });

  it.each([
    ["fails", true],
    ["is stopped with no fault told", false],
  ])("leaves no room for the card when the page of the plugin %s", async (_, fault) => {
    await opened();
    act(() => last().stopped(fault));

    expect(document.querySelector("[data-card]")).toBeNull();
  });

  it("tries the card again when the plugin is opened anew", async () => {
    await opened();
    act(() => last().stopped(false));
    act(() => setOpen([official()]));

    await waitFor(() => expect(made).toHaveLength(2));
  });

  it("takes no room and no focus until it says how tall it is, and again with nothing to say", async () => {
    await opened();
    const room = document.querySelector("[data-card]") as HTMLElement;
    expect(last().frame.style.height).toBe("0px");
    expect([room.hasAttribute("data-empty"), last().frame.tabIndex]).toEqual([true, -1]);

    await resize(24);
    expect(last().frame.style.height).toBe("24px");
    expect([room.hasAttribute("data-empty"), last().frame.tabIndex]).toEqual([false, 0]);

    await resize(0);
    expect([room.hasAttribute("data-empty"), last().frame.tabIndex]).toEqual([true, -1]);
    await expect(last().methods["card.resize"].run({ height: "tall" })).rejects.toThrow();
  });

  it("stands no taller than the contract lets a card ask", async () => {
    const { methods } = JSON.parse(
      readFileSync(above("packages/tisty-api/contract/openrpc.json"), "utf8"),
    ) as { methods: { name: string; "x-tisty-limits"?: { heightMost: number } }[] };
    const tallest = methods.find((one) => one.name === "card.resize")?.["x-tisty-limits"]
      ?.heightMost;
    await opened();

    await resize(12_000);

    expect(tallest).toBe(2_400);
    expect(last().frame.style.height).toBe(`${tallest}px`);
  });

  it("opens each document as tall as its card last was", async () => {
    const view = await opened();
    await resize(180);
    view.rerender(<Shown file="other.md" />);
    await waitFor(() => expect(made).toHaveLength(2));
    expect(made[0].stop).toHaveBeenCalled();
    expect(last().frame.style.height).toBe("0px");
    expect(last().plugin.card).toEqual(told({ doc: "other.md" }));

    view.rerender(<Shown />);
    await waitFor(() => expect(made).toHaveLength(3));
    expect(last().frame.style.height).toBe("180px");
  });

  it("tells the same page when the person locks or edits it, or its files change", async () => {
    const view = await opened();
    view.rerender(<Shown editing />);
    expect(last().call).toHaveBeenLastCalledWith("card.changed", told({ editing: true }), 2000);

    view.rerender(<Shown editing one={doc({ print: "p9" })} />);
    expect(last().call).toHaveBeenCalledTimes(2);

    view.rerender(<Shown locked />);
    await act(async () => undefined);
    expect(last().call).toHaveBeenLastCalledWith("card.changed", told({ locked: true }), 2000);

    last().call.mockClear();
    act(() => void window.dispatchEvent(new Event(AGENTS_CHANGED)));
    expect(last().call).toHaveBeenCalledWith("card.changed", told({ locked: true }), 2000);
    expect(made).toHaveLength(1);
  });

  it("tells the same page again when the window gets the focus back, not when the page does", async () => {
    await opened();
    last().call.mockClear();
    act(() => void window.dispatchEvent(new Event("focus")));
    expect(last().call).not.toHaveBeenCalled();
    act(() => {
      for (const back of focused) back();
    });
    expect(last().call).toHaveBeenCalledWith("card.changed", told(), 2000);
  });

  it("is named by its title in the language Tisty speaks", async () => {
    await opened();
    expect(last().frame.title).toBe("Files");
    act(() => adopt("es"));
    expect(last().frame.title).toBe("Archivos");
  });
});

describe("the card while the Agents plugin does not draw", () => {
  const away = () => screen.queryByText(fill("pluginNotOpen", t("welcomePluginAgents")));
  afterEach(() => tellWent([]));

  it("says the plugin is shut, with a way to try again, and that Tisty still syncs", async () => {
    setOpen([]);
    render(<Shown />);

    expect(await screen.findByText(fill("pluginNotOpen", t("welcomePluginAgents")))).toBeTruthy();
    expect(screen.getByRole("button", { name: t("tryAgain") })).toBeTruthy();
    expect(document.body.textContent).toContain(t("agentsStillSynced"));
  });

  it("says nothing once the person turned it off", async () => {
    setOpen([]);
    render(<Shown />);
    await screen.findByRole("button", { name: t("tryAgain") });

    act(() => tellWent(["agents"]));

    expect(away()).toBeNull();
    expect(screen.queryByRole("button", { name: t("tryAgain") })).toBeNull();
    expect(document.body.textContent).not.toContain(t("agentsStillSynced"));
  });

  it("says nothing while a card is mounted, though the plugin of Agents is not open", async () => {
    ipc.card = mounted();
    setOpen([plugin()]);
    await opened();
    await act(async () => undefined);

    expect(away()).toBeNull();
    act(() => last().stopped(true));
    expect(await screen.findByText(fill("pluginNotOpen", t("welcomePluginAgents")))).toBeTruthy();
  });
});

describe("the card while the open plugin of Agents draws nothing on it", () => {
  const said = (word: "pluginCardStopped" | "pluginCardUnread") =>
    screen.queryByText(fill(word, t("welcomePluginAgents")));
  const silent = () => {
    expect(said("pluginCardStopped")).toBeNull();
    expect(said("pluginCardUnread")).toBeNull();
    expect(document.querySelector('[data-away="agents"]')).toBeNull();
  };
  afterEach(() => tellWent([]));

  it("says its page stopped, and draws the card again on the press", async () => {
    await opened();
    act(() => last().stopped(true));

    expect(said("pluginCardStopped")).toBeTruthy();
    expect(document.body.textContent).toContain(t("agentsStillSynced"));
    await act(async () => screen.getByRole("button", { name: t("tryAgain") }).click());

    await waitFor(() => expect(made).toHaveLength(2));
    silent();
  });

  it("says it cannot read the document, and opens its settings on the press", async () => {
    ipc.card = null;
    render(<Shown />);

    await waitFor(() => expect(said("pluginCardUnread")).toBeTruthy());
    expect(document.body.textContent).toContain(t("pluginCardUnreadWhy"));
    expect(document.body.textContent).toContain(t("agentsStillSynced"));
    await act(async () => screen.getByRole("button", { name: t("pluginConfigure") }).click());

    expect(ipc.sent.filter((one) => one.cmd === "plugin_configure").map((one) => one.args)).toEqual(
      [{ id: "agents", permission: undefined }],
    );
  });

  it("says nothing while its card is mounted", async () => {
    await opened();
    await act(async () => undefined);

    silent();
  });

  it("says nothing while the card is still awaited", async () => {
    ipc.hold = new Promise(() => {});
    render(<Shown />);
    await act(async () => undefined);

    expect(ipc.calls).toContain("plugin_card");
    silent();
  });

  it("says nothing once the person turned it off", async () => {
    ipc.card = null;
    render(<Shown />);
    await waitFor(() => expect(said("pluginCardUnread")).toBeTruthy());

    act(() => {
      tellWent(["agents"]);
      setOpen([]);
    });
    await act(async () => undefined);

    silent();
  });
});

describe("the menu of a folder a card asks Tisty to open", () => {
  const folder = "/home/me/.claude/skills/review";
  const place: Place = {
    ...outside,
    at: `${folder}/SKILL.md`,
    folder,
    said: { state: "synced", writable: true } as unknown as Place["said"],
  };
  const skill = (more: Partial<Place> = {}) =>
    doc({ kind: "skill", name: "review", places: [{ ...place, ...more }] });
  const at = "{home}/.claude/skills/review/SKILL.md";
  const ask = (args: object) =>
    last().methods["card.openMenu"].run({ kind: "agent-place", path: at, x: 0, y: 0, ...args });
  const menu = () => screen.queryByRole("menu");
  const pressed = (args: object = {}) =>
    act(async () => {
      last().acted();
      expect(await ask(args)).toBeNull();
    });

  it("is Tisty's own, says which folder it is of, and pauses it", async () => {
    await opened({ one: skill() });
    expect(last().methods["card.openMenu"].permission).toBe("ui.cards");
    await pressed();

    expect(menu()?.textContent).toContain(folder);
    act(() => screen.getByRole("menuitem").click());
    expect(menu()).toBeNull();
    await waitFor(() => expect(ipc.calls).toContain("agents_turn"));
  });

  it("resumes the folder when it is paused", async () => {
    await opened({ one: skill({ said: { state: "off" } }) });
    await pressed();

    expect(screen.getByRole("menuitem").textContent).toContain(fill("agentResume", "Claude"));
  });

  it("opens only for a click or a key of the person, once for each", async () => {
    await opened({ one: skill() });
    await expect(ask({})).rejects.toMatchObject({
      code: "denied",
      data: { lacks: { by: "person", permission: "gesture", ask: "now" } },
    });
    expect(menu()).toBeNull();

    await pressed();
    await act(async () => void (await expect(ask({})).rejects.toMatchObject({ code: "denied" })));
  });

  it("answers that a place of no part of the document is missing, and leaves the click unspent", async () => {
    await opened({ one: skill() });
    last().acted();
    await expect(ask({ path: "{home}/.codex/hooks.json" })).rejects.toMatchObject({
      code: "missing",
    });
    expect(menu()).toBeNull();

    await act(async () => void (await ask({})));
    expect(menu()).not.toBeNull();
  });

  const whole = { top: 60, tall: 200 };
  it.each([
    ["past its right and its foot", whole, { x: 9_000, y: 9_000 }, { x: 700, top: 260 }],
    ["before its left and its top", whole, { x: -50, y: -9 }, { x: 100, top: 60 }],
    [
      "in the part scrolled off above",
      { top: -900, tall: 2_000 },
      { x: 10, y: 0 },
      { x: 110, top: 0 },
    ],
    [
      "in the part below the window",
      { top: 60, tall: 2_000 },
      { x: 10, y: 1_900 },
      { x: 110, top: window.innerHeight },
    ],
  ])("keeps a point %s within what is seen of the card", async (_, card, asked, kept) => {
    await opened({ one: skill() });
    last().frame.getBoundingClientRect = () => new DOMRect(100, card.top, 600, card.tall);
    const placed = vi.spyOn(keys, "placement");
    await pressed(asked);

    expect(placed.mock.calls[0][0]).toEqual({ ...kept, y: kept.top + 4, right: kept.x });
    placed.mockRestore();
  });

  it("answers the same and opens nothing where there is nothing to pause", async () => {
    await opened({ one: skill({ said: { state: "noConsent" } }) });
    await pressed();
    expect(menu()).toBeNull();
  });

  it.each([{ kind: undefined }, { kind: "doc" }, { path: 3 }, { x: "1" }, { y: Number.NaN }])(
    "refuses %o",
    async (wrong) => {
      await opened({ one: skill() });
      last().acted();
      await expect(ask(wrong)).rejects.toMatchObject({ code: "invalid" });
    },
  );

  it("leaves the buttons under the words as they are without a plugin", async () => {
    await opened({ one: skill() });
    const under = screen.getByRole("navigation", { name: t("agentCardActions") });
    expect(under.textContent).not.toContain(fill("agentPause", "Claude"));
  });
});

describe("the path of a place a card asks Tisty to copy", () => {
  const other = "/home/me/.codex/AGENTS.md";
  const both = () => doc({ places: [outside, { ...outside, at: other }] });
  const copy = (args: object) =>
    last().methods["card.copyPath"].run({ kind: "agent-place", ...args });
  const code = async (args: object) =>
    ((await copy(args).catch((error) => error)) as { code?: string } | null)?.code;
  const given = (over: Partial<OpenPlugin> = {}) =>
    plugin({
      id: "agents",
      name: "Agents",
      provenance: "reviewedToChangeTisty",
      granted: ["ui.cards", "docs.read", "ui.copy"],
      ...over,
    });
  beforeEach(() => setOpen([given()]));

  it.each([
    ["never", {}],
    ["settings", { off: ["ui.copy"] }],
  ])("is denied without ui.copy, asked %s, and spends no press", async (ask, over) => {
    setOpen([given({ granted: ["ui.cards", "docs.read"], ...over })]);
    await opened({ one: both() });
    const at = "{home}/.claude/CLAUDE.md";
    last().acted();

    await expect(copy({ path: at })).rejects.toMatchObject({
      code: "denied",
      data: { lacks: { by: "person", permission: "ui.copy", ask } },
    });
    expect(ipc.copied).toEqual([]);
    await act(async () => {
      expect(
        await last().methods["card.openMenu"].run({ kind: "agent-place", path: at, x: 0, y: 0 }),
      ).toBeNull();
    });
  });

  it.each([
    ["{home}/.claude/CLAUDE.md", AT],
    ["{home}/.codex/AGENTS.md", other],
  ])("is the whole one of %s, which the page is never told", async (at, text) => {
    await opened({ one: both() });
    expect(last().methods["card.copyPath"].permission).toBe("ui.cards");
    last().acted();

    expect(await copy({ path: at })).toBeNull();
    expect(ipc.copied).toEqual([{ id: "agents", content: { text } }]);
  });

  it("is copied only for a click or a key of the person, once for each", async () => {
    await opened({ one: both() });
    const at = "{home}/.claude/CLAUDE.md";
    await expect(copy({ path: at })).rejects.toMatchObject({
      code: "denied",
      data: { lacks: { by: "person", permission: "gesture", ask: "now" } },
    });

    last().acted();
    const answers = await Promise.all([code({ path: at }), code({ path: at })]);
    expect(answers.filter((one) => one === "denied")).toHaveLength(1);
    expect(ipc.copied).toHaveLength(1);
  });

  it.each([
    ["missing", { path: "{home}/.codex/hooks.json" }],
    ["missing", { path: AT }],
    ["invalid", { path: 3 }],
    ["invalid", { kind: undefined, path: "{home}/.claude/CLAUDE.md" }],
    ["invalid", { kind: "doc", path: "{home}/.claude/CLAUDE.md" }],
  ])("is refused as %s for %o, and nothing is copied", async (why, args) => {
    await opened({ one: both() });
    last().acted();
    expect(await code(args)).toBe(why);
    expect(ipc.copied).toEqual([]);
  });

  it("is refused as invalid with no arguments at all", async () => {
    await opened({ one: both() });
    last().acted();

    await expect(last().methods["card.copyPath"].run(null)).rejects.toMatchObject({
      code: "invalid",
    });
    expect(ipc.copied).toEqual([]);
  });

  it.each([
    ["failed", "failed"],
    ["stopped", "stopped"],
    ["denied", "failed"],
  ])("passes on %s from the copy as %s", async (told, why) => {
    ipc.refusal = { code: told };
    await opened({ one: both() });
    last().acted();
    expect(await code({ path: "{home}/.claude/CLAUDE.md" })).toBe(why);
  });
});

describe("what a card asks to write", () => {
  const keep = () =>
    act(async () => {
      last().acted();
      await last().methods["agents.keep"].run({});
    });

  it("waits for the words not saved yet, then ends the writing and reads the document again", async () => {
    await opened({ editing: true });
    await keep();

    expect(asks.order).toEqual(["saved", "asked"]);
    expect(hands.onEdit).toHaveBeenCalledWith(false);
    await waitFor(() => expect(hands.onTaken).toHaveBeenCalled());
    await waitFor(() => expect(desk.papersChanged).toHaveBeenCalled());
  });

  it("tries a hook with the words saved, and leaves the person writing", async () => {
    await opened({ editing: true });
    await act(async () => {
      last().acted();
      await last().methods["agents.runHook"].run({});
    });

    expect(asks.order).toEqual(["saved", "tried"]);
    expect(hands.onEdit).not.toHaveBeenCalled();
    expect(desk.papersChanged).not.toHaveBeenCalled();
  });

  it("takes the hooks of the agents, and no script of its own", async () => {
    await opened();

    for (const name of ["agents.createHook", "agents.setHook", "agents.setHookEntry"])
      expect(last().methods[name].permission).toBe("agents.hooks");
    expect(last().methods["processes.run"]).toBeUndefined();
  });

  it.each(["declined", "failed"])(
    "leaves the person writing when it ends as %s",
    async (answer) => {
      asks.answer = { answer };
      await opened({ editing: true });
      await keep();

      expect(hands.onEdit).not.toHaveBeenCalled();
      expect(hands.onTaken).not.toHaveBeenCalled();
    },
  );

  it("asks nothing when the words could not be saved, and the person is told", async () => {
    hands.onSettle.mockRejectedValueOnce({ code: "unsavedStays" });
    await opened();
    last().acted();

    await expect(last().methods["agents.keep"].run({})).rejects.toMatchObject({ code: "failed" });
    expect(asks.order).toEqual([]);
    expect(hands.onError).toHaveBeenCalledWith(t("unsavedStays"));
  });
});

describe("what a card asks ahead", () => {
  const READ = ["agents.get", "docs.get"];
  const GRANTED = ["ui.cards", "docs.read", "agents.read"];
  const AHEAD = [{ method: "agents.get" }, { method: "docs.get" }] as const;
  const reader = (granted = GRANTED, ahead: readonly PluginCardAhead[] = AHEAD) => {
    const { contributes } = plugin();
    const cards = contributes.cards?.map((one) => ({ ...one, ahead }));
    return plugin({ granted, contributes: { ...contributes, cards } });
  };
  const without = (lacked: string) => reader(GRANTED.filter((one) => one !== lacked));
  const ask = (method: string, id = FILE) => last().methods[method].run({ id });
  const askedFor = () => ipc.asked.map(({ method, args }) => ({ method, args }));
  const both = (id = FILE) => READ.map((method) => ({ method, args: { id } }));
  const tokens = () => ipc.asked.slice(0, 2).map((one) => one.call);
  const answered = (from: number, word: string, to = from + 2) => {
    for (const one of ipc.asked.slice(from, to)) one.answer(`${word} ${one.method}`);
  };
  const askedAnew = async () => {
    const got = READ.map((method) => ask(method));
    expect(askedFor()).toEqual([...both(), ...both()]);
    answered(0, "old");
    answered(2, "new");
    expect(await Promise.all(got)).toEqual(["new agents.get", "new docs.get"]);
  };

  beforeEach(() => {
    ipc.held = READ;
    ipc.card = mounted();
    setOpen([reader()]);
  });

  it("asks both before the card asks anything, and hands it those answers", async () => {
    await opened();
    expect(askedFor()).toEqual(both());
    answered(0, "early");

    expect(await Promise.all(READ.map((method) => ask(method)))).toEqual([
      "early agents.get",
      "early docs.get",
    ]);
    expect(ipc.asked).toHaveLength(2);
    expect(ipc.cancelled).toEqual([]);
  });

  it.each(READ)(
    "hands the card the refusal of %s, asked ahead, and the other answer",
    async (no) => {
      await opened();
      const data = { id: FILE };
      for (const one of ipc.asked)
        if (one.method === no) one.refuse({ code: -1, message: "denied", data });
        else one.answer(`early ${one.method}`);

      for (const method of READ)
        if (method === no)
          await expect(ask(method)).rejects.toMatchObject({ code: "denied", data });
        else expect(await ask(method)).toBe(`early ${method}`);
      expect(ipc.asked).toHaveLength(2);
    },
  );

  it("asks nothing ahead for a card that did not say so, an official's too", async () => {
    ipc.card = officials();
    setOpen([{ ...official(), granted: GRANTED }]);
    await opened();

    expect(ipc.asked).toEqual([]);
  });

  it("asks only for what the card said, in its order", async () => {
    setOpen([reader(GRANTED, [...AHEAD].reverse())]);
    const view = await opened();
    expect(askedFor()).toEqual(both().reverse());

    view.unmount();
    ipc.asked.length = 0;
    setOpen([reader(GRANTED, [{ method: "docs.get" }])]);
    render(<Shown />);
    await waitFor(() => expect(askedFor()).toEqual([{ method: "docs.get", args: { id: FILE } }]));
  });

  it.each([
    ["agents.read", "docs.get"],
    ["docs.read", "agents.get"],
  ])("without %s asks ahead only %s", async (lacked, left) => {
    setOpen([without(lacked)]);
    await opened();

    expect(askedFor()).toEqual([{ method: left, args: { id: FILE } }]);
  });

  it("never hands the card of another document what was asked for the one before", async () => {
    const view = await opened();
    view.rerender(<Shown file="other.md" />);
    await waitFor(() => expect(made).toHaveLength(2));
    expect(ipc.cancelled).toEqual(tokens());
    expect(askedFor()).toEqual([...both(), ...both("other.md")]);
    answered(2, "other");
    answered(0, "late");

    expect(await Promise.all(READ.map((method) => ask(method, "other.md")))).toEqual([
      "other agents.get",
      "other docs.get",
    ]);
    expect(ipc.asked).toHaveLength(4);
  });

  it("hands nothing asked ahead to a call for another document", async () => {
    await opened();
    answered(0, "early");

    const got = ask("agents.get", "other.md");
    expect(askedFor()[2]).toEqual({ method: "agents.get", args: { id: "other.md" } });
    answered(2, "other");

    expect(await got).toBe("other agents.get");
    expect(ipc.cancelled).toEqual([ipc.asked[0].call]);
  });

  it.each([
    [
      "the places of the document change",
      (view: ReturnType<typeof render>) =>
        view.rerender(<Shown one={doc({ places: [{ ...outside, at: "/elsewhere" }] })} />),
    ],
    [
      "the document is locked",
      (view: ReturnType<typeof render>) => view.rerender(<Shown locked />),
    ],
    [
      "the agents change",
      () => void act(() => void window.dispatchEvent(new Event(AGENTS_CHANGED))),
    ],
  ])("asks again when %s before the card asks", async (_, changes) => {
    const view = await opened();
    changes(view);
    await act(async () => undefined);
    expect(made).toHaveLength(1);
    expect(ipc.cancelled).toEqual(tokens());

    await askedAnew();
  });

  it.each([
    ["agents.read", "docs.get"],
    ["docs.read", "agents.get"],
  ])("drops what was asked while the plugin still had %s", async (taken, left) => {
    await opened();
    act(() => setOpen([without(taken)]));
    await waitFor(() => expect(made).toHaveLength(2));
    expect(ipc.cancelled).toEqual(tokens());
    expect(askedFor()).toEqual([...both(), { method: left, args: { id: FILE } }]);
    answered(0, "old");
    answered(2, "new");

    expect(await ask(left)).toBe(`new ${left}`);
  });

  it("asks again after the card writes and before it takes what was asked ahead", async () => {
    await opened();
    await act(async () => {
      last().acted();
      await last().methods["agents.runHook"].run({});
    });
    expect(asks.order).toEqual(["saved", "tried"]);
    expect(ipc.cancelled).toEqual(tokens());

    await askedAnew();
  });
});

describe("the click behind what a card asks", () => {
  it("counts from the call, however long the words take to be kept", async () => {
    let settled = () => {};
    hands.onSettle.mockImplementationOnce(
      () =>
        new Promise<undefined>((done) => {
          settled = () => done(undefined);
        }),
    );
    await opened();
    const clock = vi.spyOn(performance, "now");
    clock.mockReturnValue(1_000);
    last().acted();
    const asked = last().methods["agents.keep"].run({});
    await waitFor(() => expect(hands.onSettle).toHaveBeenCalled());
    clock.mockReturnValue(9_000);
    settled();

    await act(async () => void (await asked));
    expect(asks.order).toEqual(["asked"]);
    clock.mockRestore();
  });

  it("is needed before the words are touched at all", async () => {
    await opened();

    await expect(last().methods["agents.keep"].run({})).rejects.toThrow("denied");
    expect(hands.onSettle).not.toHaveBeenCalled();
  });
});

describe("the heights kept", () => {
  it("keeps the last two hundred and lets the oldest go", () => {
    for (let at = 0; at <= 200; at += 1) keepHeight(mounted(), `${at}.md`, at + 1);

    expect(heightOf(mounted(), "0.md")).toBe(0);
    expect(heightOf(mounted(), "1.md")).toBe(2);
    expect(heightOf(mounted(), "200.md")).toBe(201);
    expect(Object.keys(JSON.parse(localStorage.getItem("tisty.cards") ?? "{}"))).toHaveLength(200);
  });
});

describe("approving and registering a hook on a card an official draws", () => {
  const look: HookLook = {
    file: "claude-rule.md",
    name: "guard.sh",
    script: "echo guarded\nexit 2\n",
    event: "before-tool",
    tools: "shell",
    timeout: 10,
    agents: ["claude-code"],
    print: "print-2",
    state: "changed",
    door: true,
    kept: true,
    here: [
      {
        agent: "claude-code",
        name: "Claude Code",
        at: "/home/me/.claude/settings.json",
        takes: true,
        installed: true,
        present: false,
        here: false,
        apart: false,
        unread: false,
        trustedByHand: false,
        stuck: null,
      },
    ],
    distros: [],
    missing: null,
    came: null,
  };
  const proposal: AgentDoc["proposal"] = {
    print: "q1",
    via: "Claude Code",
    at: "2026-11-19T10:42:00Z",
    stale: false,
    unfit: null,
    against: "registered",
    signals: [],
    lines: [{ side: "file", text: "exit 2" }],
  };
  const sent = (cmd: string) => ipc.sent.filter((one) => one.cmd === cmd);
  const press = (name: string) => act(async () => screen.getByRole("button", { name }).click());
  const approved = async () => {
    await opened({ one: doc({ kind: "hook", name: "hours.sh", proposal }) });
    await press(t("agentApproveRegister"));
    return screen.findByRole("dialog");
  };
  beforeEach(() => {
    ipc.replies = {
      agent_hook_look: () => Promise.resolve(look),
      agent_hook_register: () => Promise.resolve({ ...look, state: "registered" }),
    };
  });

  it("asks with the new script, registers on the yes and tells the card again", async () => {
    const dialog = await approved();
    expect(screen.getAllByRole("dialog")).toHaveLength(1);
    expect(dialog.querySelector("pre")?.textContent).toBe(look.script);
    expect(sent("agent_hook_register")).toEqual([]);

    last().call.mockClear();
    await press(t("agentHookAskYes"));

    expect(sent("agent_hook_register").map((one) => one.args)).toEqual([
      { file: FILE, print: "print-2", distro: null },
    ]);
    await waitFor(() =>
      expect(last().call).toHaveBeenCalledWith("card.changed", told({ rowsAbove: true }), 2000),
    );
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(hands.onError).not.toHaveBeenCalled();
  });

  it("tells in plain words why it could not be registered", async () => {
    ipc.replies.agent_hook_register = () => Promise.reject({ code: "agentHookChangedSince" });
    await approved();
    await press(t("agentHookAskYes"));

    await waitFor(() => expect(hands.onError).toHaveBeenCalledWith(t("agentHookChangedSince")));
  });

  it("opens nothing for the request of another file", async () => {
    await opened({ one: doc({ kind: "hook", name: "hours.sh" }) });
    await act(async () => askHookRegister("other.md"));

    expect(sent("agent_hook_look")).toEqual([]);
    expect(screen.queryByRole("dialog")).toBeNull();
  });
});
