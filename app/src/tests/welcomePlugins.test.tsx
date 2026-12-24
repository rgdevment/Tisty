import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { adopt, t } from "../locales";
import news from "../news.json";
import { OFFICIAL_ICONS } from "../officialIcons";
import Glyph from "../ui/Glyph";
import News from "../ui/News";
import Welcome from "../ui/Welcome";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  answers: {} as Record<string, () => Promise<unknown>>,
}));

const flags = vi.hoisted(() => ({ plugins: true, community: false }));

vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  get PLUGINS() {
    return flags.plugins;
  },
  get COMMUNITY_PLUGINS() {
    return flags.community;
  },
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return ipc.answers[cmd]?.() ?? Promise.resolve(null);
  },
}));

vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => {}) }));

const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const press = async (name: string | RegExp) =>
  userEvent.click(await screen.findByRole("button", { name }));

const dot = () => screen.getByRole("progressbar").getAttribute("aria-valuenow");
const dots = () => screen.getByRole("progressbar").getAttribute("aria-valuemax");

const toCopies = async () => {
  await press(t("welcomeNext"));
  await screen.findByTestId("welcome-alone");
};

const toSigning = async () => {
  await toCopies();
  await userEvent.click(screen.getByTestId("welcome-alone"));
  await screen.findByRole("textbox", { name: t("alias") });
};

const toPlugins = async () => {
  await toSigning();
  await press(t("welcomeNotNow"));
  await screen.findByText(t("welcomePlugins"));
};

const toFolder = async () => {
  await toCopies();
  await press(/cloud through a folder/i);
  await press(/google drive/i);
  await press(/save here/i);
};

beforeEach(() => {
  flags.plugins = true;
  flags.community = false;
  ipc.calls = [];
  ipc.answers = {
    keepers: () =>
      Promise.resolve([
        { key: "drive", named: "Google Drive", at: "G:/My Drive", into: "G:/My Drive/Tisty" },
      ]),
    keeper_of: () => Promise.resolve({ into: "G:/My Drive/Tisty", keeper: "plain" }),
    sync_state: () => Promise.resolve({ mode: "alone", meetsPlugins: false }),
    sync_now: () => Promise.resolve({ carried: "came", undecided: [] }),
    place_peek: () => Promise.resolve({ fresh: true, holds: false }),
    joining: () => Promise.resolve({ kin: "strangers", fresh: true, holds: false, alias: null }),
    agents_state: () => Promise.resolve({ assistants: [] }),
    wiring: () => Promise.resolve([]),
    news: () => Promise.resolve([]),
  };
  adopt("en");
});

describe("the plugins step of the welcome", () => {
  it("stands between the alias and the agents", async () => {
    render(<Welcome onDone={vi.fn()} />);

    await toPlugins();

    expect(dot()).toBe("4");
    expect(dots()).toBe("5");
    expect(screen.queryByText(t("welcomePluginsSame"))).toBeNull();
    expect(screen.queryByText(t("welcomeAgents"))).toBeNull();
    for (const name of [
      "welcomePluginDiary",
      "welcomePluginIdeas",
      "welcomePluginBrain",
      "welcomePluginDiagrams",
      "welcomePluginAgents",
    ] as const) {
      expect(screen.getByText(t(name))).toBeTruthy();
    }
  });

  it("follows a signed alias too", async () => {
    render(<Welcome onDone={vi.fn()} />);
    await toSigning();
    await userEvent.type(screen.getByRole("textbox", { name: t("alias") }), "someone");

    await press(t("welcomeSigned"));

    expect(await screen.findByText(t("welcomePlugins"))).toBeTruthy();
  });

  it("remembers they were met and goes on to the agents", async () => {
    render(<Welcome onDone={vi.fn()} />);
    await toPlugins();
    expect(sent("plugins_met")).toHaveLength(0);

    await press(t("welcomeNext"));

    expect(await screen.findByText(t("welcomeAgents"))).toBeTruthy();
    expect(sent("plugins_met")).toHaveLength(1);
    expect(dot()).toBe("5");
  });

  it("goes on to the agents even when remembering it fails", async () => {
    ipc.answers.plugins_met = () => Promise.reject(new Error("disk full"));
    render(<Welcome onDone={vi.fn()} />);
    await toPlugins();

    await press(t("welcomeNext"));

    expect(await screen.findByText(t("welcomeAgents"))).toBeTruthy();
    expect(sent("plugins_met")).toHaveLength(1);
  });

  it("is the way back from the agents, and leads back to the alias", async () => {
    render(<Welcome onDone={vi.fn()} />);
    await toPlugins();
    await press(t("welcomeNext"));
    await screen.findByText(t("welcomeAgents"));

    await press(t("welcomeBack"));
    expect(await screen.findByText(t("welcomePlugins"))).toBeTruthy();

    await press(t("welcomeBack"));
    expect(await screen.findByRole("textbox", { name: t("alias") })).toBeTruthy();
  });

  it("has no way back to an alias it never asked for", async () => {
    ipc.answers.place_peek = () => Promise.resolve({ fresh: true, holds: true });
    ipc.answers.joining = () =>
      Promise.resolve({ kin: "strangers", fresh: true, holds: true, alias: "someone" });
    render(<Welcome onDone={vi.fn()} />);

    await toFolder();

    expect(await screen.findByText(t("welcomePlugins"))).toBeTruthy();
    expect(screen.queryByRole("button", { name: t("welcomeBack") })).toBeNull();
    expect(dots()).toBe("4");

    await press(t("welcomeNext"));
    await screen.findByText(t("welcomeAgents"));
    await press(t("welcomeBack"));
    expect(await screen.findByText(t("welcomePlugins"))).toBeTruthy();
  });

  it("has no way back to the alias once the copying was hidden", async () => {
    ipc.answers.sync_now = () => new Promise(() => {});
    render(<Welcome onDone={vi.fn()} />);
    await toFolder();

    await press(t("welcomeKeepWorking"));

    expect(await screen.findByText(t("welcomePlugins"))).toBeTruthy();
    expect(screen.queryByRole("button", { name: t("welcomeBack") })).toBeNull();
  });

  it("is not there with the plugins off", async () => {
    flags.plugins = false;
    vi.resetModules();
    const { adopt: speak } = await import("../locales");
    const { default: Plain } = await import("../ui/Welcome");
    speak("en");
    render(<Plain onDone={vi.fn()} />);
    await toSigning();

    await press(t("welcomeNotNow"));

    expect(await screen.findByText(t("welcomeAgents"))).toBeTruthy();
    expect(dots()).toBe("4");
    expect(screen.queryByText(t("welcomePlugins"))).toBeNull();
    await press(t("welcomeBack"));
    expect(await screen.findByRole("textbox", { name: t("alias") })).toBeTruthy();
  });
});

describe("the plugins for who was already welcomed", () => {
  const due = () => {
    ipc.answers.sync_state = () => Promise.resolve({ meetsPlugins: true });
  };

  it("shows the step alone, with no dots and no way back", async () => {
    due();
    render(<News />);

    expect(await screen.findByText(t("welcomePlugins"))).toBeTruthy();
    expect(screen.getByText(t("welcomePluginsSame"))).toBeTruthy();
    expect(screen.queryByRole("progressbar")).toBeNull();
    expect(screen.queryByRole("button", { name: t("welcomeBack") })).toBeNull();
    expect(sent("plugins_met")).toHaveLength(0);
  });

  it("draws each one with the icon it has in the sidebar", async () => {
    due();
    render(<News />);
    await screen.findByText(t("welcomePlugins"));
    const drawn = (name: string) =>
      screen.getByText(name).closest("li")?.querySelector("svg")?.innerHTML;
    const iconOf = (icon: (typeof OFFICIAL_ICONS)[keyof typeof OFFICIAL_ICONS]) =>
      render(<Glyph name={icon} />).container.querySelector("svg")?.innerHTML;

    expect(drawn(t("welcomePluginDiary"))).toBe(iconOf(OFFICIAL_ICONS.diary));
    expect(drawn(t("welcomePluginIdeas"))).toBe(iconOf(OFFICIAL_ICONS.ideas));
    expect(drawn(t("welcomePluginBrain"))).toBe(iconOf(OFFICIAL_ICONS.brainsty));
    expect(drawn(t("welcomePluginDiagrams"))).toBe(iconOf(OFFICIAL_ICONS.diagrams));
    expect(drawn(t("welcomePluginAgents"))).toBe(iconOf(OFFICIAL_ICONS.agents));
  });

  it("closes with Got it and remembers it", async () => {
    due();
    render(<News />);

    await press(t("gotIt"));

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(sent("plugins_met")).toHaveLength(1);
  });

  it("closes with Escape and remembers it", async () => {
    due();
    render(<News />);
    await screen.findByRole("dialog");

    await userEvent.keyboard("{Escape}");

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(sent("plugins_met")).toHaveLength(1);
  });

  it("never opens over the welcome, nor counts as seen by staying out", async () => {
    due();
    render(
      <>
        <Welcome onDone={() => {}} />
        <News />
      </>,
    );

    await waitFor(() => expect(sent("sync_state").length).toBeGreaterThanOrEqual(2));
    await new Promise((later) => setTimeout(later, 20));
    expect(screen.getAllByRole("dialog")).toHaveLength(1);
    expect(screen.getByText(t("welcomeTongue"))).toBeTruthy();
    expect(sent("plugins_met")).toHaveLength(0);
  });

  it.each([
    [false, 1],
    [true, 0],
  ])("tells of the community to come only while it is closed: open %s", async (open, times) => {
    flags.community = open;
    due();
    render(<News />);

    await screen.findByText(t("welcomePlugins"));
    expect(screen.queryAllByText(t("welcomePluginsMore"))).toHaveLength(times);
  });

  it("stays quiet for who already met them", async () => {
    render(<News />);

    await waitFor(() => expect(sent("sync_state")).toHaveLength(1));
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("waits until the news are closed, so there is one dialog at a time", async () => {
    due();
    ipc.answers.news = () => Promise.resolve([news[0].version]);
    render(<News />);

    await screen.findByRole("button", { name: t("newsOk") });
    expect(screen.getAllByRole("dialog")).toHaveLength(1);
    expect(screen.queryByText(t("welcomePlugins"))).toBeNull();
    expect(sent("sync_state")).toHaveLength(0);

    await press(t("newsOk"));

    expect(await screen.findByText(t("welcomePlugins"))).toBeTruthy();
    expect(screen.getAllByRole("dialog")).toHaveLength(1);
  });

  it("still shows when the news could not be read", async () => {
    due();
    ipc.answers.news = () => Promise.reject(new Error("unreadable"));
    render(<News />);

    expect(await screen.findByText(t("welcomePlugins"))).toBeTruthy();
  });

  it("never shows with the plugins off", async () => {
    flags.plugins = false;
    due();
    render(<News />);

    await waitFor(() => expect(sent("news")).toHaveLength(1));
    await new Promise((later) => setTimeout(later, 20));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(sent("sync_state")).toHaveLength(0);
  });
});
