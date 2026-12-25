import { render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const ipc = vi.hoisted(() => ({ calls: [] as string[] }));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    ipc.calls.push(cmd);
    if (cmd === "diary_policy")
      return Promise.resolve({ agents: "ask", asksFrom: null, behind: [], asks: [] });
    if (cmd === "diary_of")
      return Promise.resolve({
        book: "b-1",
        page: "p-1",
        day: "Monday 16",
        open: false,
        asks: true,
      });
    return Promise.resolve(null);
  },
}));

vi.mock("../ui/Page", () => ({ default: () => null }));

const flagged = async (plugins: boolean) => {
  vi.resetModules();
  vi.doMock("../featureFlags", async (real) => ({
    ...(await real<typeof import("../featureFlags")>()),
    PICK_UP_AND_RELAY: false,
    PHONE_JOINING: false,
    PLUGINS: plugins,
    COMMUNITY_PLUGINS: false,
  }));
  const { adopt, t } = await import("../locales");
  adopt("en");
  return t;
};

const loaded = async (plugins: boolean) => {
  const t = await flagged(plugins);
  const { found, offered } = await import("../settingsRows");
  const { default: Agents } = await import("../ui/Agents");
  const { IDLE } = await import("../ui/working");
  const { knownFor } = await import("./knownFor");
  render(
    <Agents
      busy={IDLE}
      quietly={() => {}}
      tell={() => {}}
      fail={() => {}}
      known={knownFor()}
      sent="door"
    />,
  );
  const hits = found(t("agentsDiary")).map((one) => one.id);
  return { t, offered: offered("diaryReach"), hits };
};

beforeEach(() => {
  ipc.calls = [];
});

afterEach(() => vi.doUnmock("../featureFlags"));

describe("the diary's card in Settings behind the plugins flag", () => {
  it("is neither drawn, found nor asked for while the flag is off", async () => {
    const { t, offered, hits } = await loaded(false);
    expect(screen.getByRole("tabpanel")).toBeTruthy();
    expect(screen.queryByRole("radiogroup", { name: t("agentsDiary") })).toBeNull();
    expect(document.getElementById("setting-diaryReach")).toBeNull();
    expect(ipc.calls).not.toContain("diary_policy");
    expect(offered).toBe(false);
    expect(hits).not.toContain("diaryReach");
  });

  it("is drawn and found once the flag is on", async () => {
    const { t, offered, hits } = await loaded(true);
    await waitFor(() =>
      expect(screen.getByRole("radiogroup", { name: t("agentsDiary") })).toBeTruthy(),
    );
    expect(offered).toBe(true);
    expect(hits).toContain("diaryReach");
  });
});

describe("the diary's own header behind the plugins flag", () => {
  const header = async (plugins: boolean) => {
    const t = await flagged(plugins);
    const { default: DiaryView } = await import("../ui/DiaryView");
    render(
      <DiaryView
        above={null}
        file="p-1"
        body={"# November\n"}
        title="November"
        book="Diario 2026"
        fresh={0}
        writable
        onDoc={() => {}}
        onTask={() => {}}
        onBefore={() => Promise.resolve()}
        onWritten={() => {}}
        onError={() => {}}
      />,
    );
    return t;
  };

  it("says what it says today while the flag is off", async () => {
    const t = await header(false);
    expect(await screen.findByRole("button", { name: t("diaryHidden") })).toBeTruthy();
    expect(screen.queryByRole("button", { name: t("diaryAsks") })).toBeNull();
  });

  it("says that the agents ask once the flag is on", async () => {
    const t = await header(true);
    expect(await screen.findByRole("button", { name: t("diaryAsks") })).toBeTruthy();
  });
});
