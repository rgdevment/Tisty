import { act, cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { Lacks } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

const configure = vi.hoisted(() => vi.fn(() => Promise.resolve()));
vi.mock("../api/pluginKeeping", () => ({ pluginConfigure: configure }));
vi.mock("../api/plugins", () => ({
  callToken: () => "token",
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  pluginStanding: vi.fn(),
  pluginFoldersKept: vi.fn(),
  pluginKnock: vi.fn(async () => undefined),
  openFilesSettings: vi.fn(async () => undefined),
}));
vi.mock("../api/events", () => ({ onTold: async () => () => undefined }));

import { openFilesSettings, pluginFoldersKept, pluginKnock, pluginStanding } from "../api/plugins";
import { fill, t } from "../locales";
import { handOf } from "../plugins/gesture";
import { setOpen } from "../plugins/host";
import { canOf } from "../plugins/keeping";
import { follows, forgetLacking, lookAgain, onChange, tellsLacking } from "../plugins/lacking";
import PluginWrote from "../plugins/PluginWrote";
import {
  asksPermissions,
  CHECK_METHOD,
  forgetRequests,
  MOST_QUESTIONS,
  REQUEST_METHOD,
} from "../plugins/permissions";
import PluginAsking from "../ui/PluginAsking";
import { SETTLES_MS } from "../ui/settled";

const standing = vi.mocked(pluginStanding);
const folders = vi.mocked(pluginFoldersKept);
const knock = vi.mocked(pluginKnock);
const settings = vi.mocked(openFilesSettings);

const DOCUMENTS = "/Users/ana/Documents";
const NOW: Lacks = { by: "system", permission: "folders", ask: "now" };
const SETTINGS: Lacks = { ...NOW, ask: "settings" };
const SHUT: Lacks = { ...NOW, ask: "never" };
const GRANT: Lacks = { by: "person", permission: "linked.read", ask: "settings" };
const SILENCED: readonly Lacks[] = [
  { by: "person", permission: "notifications", ask: "settings" },
  { by: "system", permission: "notifications", ask: "settings" },
  { by: "system", permission: "notifications", ask: "now" },
];

const ask = async (acting = true, args: unknown = { method: "linked.get" }) => {
  const wired = { methods: {}, grants: new Map(), hand: handOf(() => acting) };
  const said = await asksPermissions("acme", wired)[REQUEST_METHOD].run(args);
  return (said as { lacks: Lacks | null }).lacks;
};

const press = async (name: string) => {
  await act(() => new Promise((done) => setTimeout(done, SETTLES_MS + 20)));
  await userEvent.click(await screen.findByRole("button", { name }));
};

beforeEach(() => {
  forgetRequests();
  configure.mockClear();
  forgetLacking();
  for (const one of [standing, folders, knock, settings]) one.mockReset();
  knock.mockResolvedValue(undefined);
  settings.mockResolvedValue(undefined);
  vi.spyOn(document, "hasFocus").mockReturnValue(true);
  setOpen([{ id: "acme", name: "Acme", granted: [] } as unknown as OpenPlugin]);
});

afterEach(() => {
  cleanup();
  setOpen(null);
});

describe("permissions.ask", () => {
  it("shows the folder to the person and knocks at the system only once they say yes", async () => {
    standing.mockResolvedValueOnce(NOW).mockResolvedValue(null);
    folders.mockResolvedValue([
      { folder: DOCUMENTS, ask: "now" },
      { folder: "/Users/ana/Desktop", ask: null },
    ]);
    render(<PluginAsking />);
    const said = ask();

    const dialog = await screen.findByRole("dialog", {
      name: fill("pluginNeedsFolderTitle", "Acme"),
    });
    expect(dialog.textContent).toContain(DOCUMENTS);
    expect(dialog.textContent).not.toContain("Desktop");
    expect(knock).not.toHaveBeenCalled();

    await press(t("pluginNeedsGo"));
    expect(await said).toBeNull();
    expect(knock).toHaveBeenCalledWith("acme", undefined);
    expect(settings).not.toHaveBeenCalled();
  });

  it("opens the system's settings when the system no longer asks", async () => {
    standing.mockResolvedValue(SETTINGS);
    folders.mockResolvedValue([{ folder: DOCUMENTS, ask: "settings" }]);
    render(<PluginAsking />);
    const said = ask();

    await screen.findByText(t("pluginNeedsFolderSettings"));
    await press(t("pluginNeedsSystem"));

    expect(await said).toEqual(SETTINGS);
    expect(settings).toHaveBeenCalledOnce();
    expect(knock).not.toHaveBeenCalled();
  });

  it("takes the person to the plugin's window for a permission of the plugin's, and never gives it itself", async () => {
    standing.mockResolvedValue(GRANT);
    render(<PluginAsking />);
    const said = ask();

    const dialog = await screen.findByRole("dialog");
    expect(within(dialog).getByText(canOf("linked.read"))).toBeTruthy();
    await press(t("pluginNeedsGrantGo"));

    expect(await said).toEqual(GRANT);
    expect(configure).toHaveBeenCalledExactlyOnceWith("acme", "linked.read");
  });

  it.each(SILENCED)("answers that notices are off, and asks nothing: %j", async (lacks) => {
    standing.mockResolvedValue(lacks);
    render(<PluginAsking />);

    expect(await ask(true, { method: "notices.show" })).toEqual(lacks);
    expect(screen.queryByRole("dialog")).toBeNull();
    for (const one of [folders, knock, settings, configure]) expect(one).not.toHaveBeenCalled();
  });

  it("asks the same thing once, whatever the person said", async () => {
    standing.mockResolvedValue(NOW);
    folders.mockResolvedValue([{ folder: DOCUMENTS, ask: "now" }]);
    render(<PluginAsking />);
    const said = ask();
    await screen.findByRole("dialog");
    await press(t("pluginTargetsNo"));
    expect(await said).toEqual(NOW);

    expect(await ask()).toEqual(NOW);
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(knock).not.toHaveBeenCalled();
  });

  it("stops at so many questions, even when each is another folder", async () => {
    standing.mockResolvedValue(NOW);
    render(<PluginAsking />);
    for (let n = 0; n < MOST_QUESTIONS; n++) {
      folders.mockResolvedValueOnce([{ folder: `/Volumes/${n}`, ask: "now" }]);
      const said = ask();
      await screen.findByRole("dialog");
      await press(t("pluginTargetsNo"));
      await said;
    }
    folders.mockResolvedValueOnce([{ folder: "/Volumes/another", ask: "now" }]);
    expect(await ask()).toEqual(NOW);
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("is denied when the person did nothing, and puts nothing on screen", async () => {
    standing.mockResolvedValue(NOW);
    render(<PluginAsking />);
    await expect(ask(false)).rejects.toMatchObject({ code: "denied" });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it.each([null, SHUT, { by: "nowhere", permission: "platform.wsl", ask: "never" } as Lacks])(
    "answers %j without asking anything",
    async (lacks) => {
      standing.mockResolvedValue(lacks);
      render(<PluginAsking />);
      expect(await ask(false)).toEqual(lacks);
      expect(folders).not.toHaveBeenCalled();
    },
  );

  it("does not count as asked a question that could not come up", async () => {
    standing.mockResolvedValue(NOW);
    folders.mockResolvedValue([{ folder: DOCUMENTS, ask: "now" }]);
    const over = document.createElement("div");
    over.setAttribute("aria-modal", "true");
    document.body.append(over);
    await expect(ask()).rejects.toMatchObject({ code: "busy" });
    over.remove();

    render(<PluginAsking />);
    const said = ask();
    expect(await screen.findByRole("dialog")).toBeTruthy();
    await press(t("pluginTargetsNo"));
    expect(await said).toEqual(NOW);
  });
});

describe("a question that comes too late", () => {
  it("does not come up once the command that asked for it ended", async () => {
    let acting = true;
    standing.mockResolvedValue(NOW);
    folders.mockImplementation(async () => {
      acting = false;
      return [{ folder: DOCUMENTS, ask: "now" }];
    });
    render(<PluginAsking />);
    const said = asksPermissions("acme", {
      methods: {},
      grants: new Map(),
      hand: handOf(() => acting),
    })[REQUEST_METHOD].run({ method: "linked.get" });
    await expect(said).rejects.toMatchObject({ code: "denied" });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("does not come up with no folder when the system let Tisty in meanwhile", async () => {
    standing.mockResolvedValueOnce(NOW).mockResolvedValue(null);
    folders.mockResolvedValue([{ folder: DOCUMENTS, ask: null }]);
    render(<PluginAsking />);
    expect(await ask()).toBeNull();
    expect(screen.queryByRole("dialog")).toBeNull();
  });
});

describe("the notice of what a plugin could not do", () => {
  const lacking = (lacks: Lacks, option = "linked.read") =>
    act(() => tellsLacking({ plugin: "acme", method: "linked.get", option, lacks }));
  const close = () => userEvent.click(screen.getByRole("button", { name: t("close") }));
  const opened = (...granted: string[]) =>
    act(() => setOpen([{ id: "acme", name: "Acme", granted } as unknown as OpenPlugin]));

  it("tells of a second permission once the person is done with the first", async () => {
    render(<PluginWrote />);
    lacking(GRANT);
    lacking({ ...GRANT, permission: "tasks.write" }, "tasks.write");
    const says = () => screen.getByRole("status").textContent;
    expect(says()).toContain(canOf("linked.read"));
    await close();
    expect(says()).toContain(canOf("tasks.write"));
  });

  it("goes away once the person gives the permission, or takes the plugin away", () => {
    render(<PluginWrote />);
    lacking(GRANT);
    opened("linked.read");
    expect(screen.queryByRole("status")).toBeNull();

    lacking(SETTINGS);
    expect(screen.getByRole("status")).toBeTruthy();
    act(() => setOpen([]));
    expect(screen.queryByRole("status")).toBeNull();
  });

  it.each(SILENCED)("does not come up for notices the person silenced: %j", (lacks) => {
    render(<PluginWrote />);
    lacking(lacks, "notices.show");
    expect(screen.queryByRole("status")).toBeNull();
  });

  it("stays when its question cannot come up over another dialog", async () => {
    standing.mockResolvedValue(NOW);
    folders.mockResolvedValue([{ folder: DOCUMENTS, ask: "now" }]);
    render(<PluginWrote />);
    lacking(NOW);
    const over = document.createElement("div");
    over.setAttribute("aria-modal", "true");
    document.body.append(over);
    await expect(ask()).rejects.toMatchObject({ code: "busy" });
    over.remove();
    expect(screen.getByRole("status")).toBeTruthy();
  });

  it("tells of another folder once the system let Tisty into the first", async () => {
    render(<PluginWrote />);
    const off = onChange("acme", () => undefined);
    follows("acme", "linked.get", "{home}/Documents/a.md", SETTINGS);
    lacking(SETTINGS);
    await close();
    off();
    standing.mockResolvedValue(null);
    await act(lookAgain);
    lacking(SETTINGS);
    expect(screen.getByRole("status")).toBeTruthy();
  });

  it("keeps the word of a folder when it is the notices of the system that came back", async () => {
    render(<PluginWrote />);
    act(() =>
      tellsLacking({
        plugin: "acme",
        method: "linked.get",
        option: "linked.read",
        lacks: SETTINGS,
      }),
    );
    expect(screen.getByRole("status")).toBeTruthy();
    follows("acme", "linked.get", undefined, SETTINGS);
    follows("acme", "notices.show", undefined, {
      by: "system",
      permission: "notifications",
      ask: "now",
    });

    standing.mockImplementation(async (_, method) => (method === "notices.show" ? null : SETTINGS));
    await act(lookAgain);

    expect(screen.getByRole("status")).toBeTruthy();
  });

  it("stops looking for changes of a plugin that is gone", async () => {
    render(<PluginWrote />);
    follows("acme", "linked.get", undefined, SETTINGS);
    act(() => setOpen([]));
    await lookAgain();
    expect(standing).not.toHaveBeenCalled();
  });

  it("names the plugin, the option and what is missing", () => {
    render(<PluginWrote />);
    lacking(SHUT);
    const notice = screen.getByRole("status");
    expect(notice.textContent).toContain(fill("pluginLacks", "Acme"));
    expect(notice.textContent).toContain(fill("pluginLacksFolder", canOf("linked.read")));
    expect(screen.queryByRole("button", { name: t("pluginLacksAsk") })).toBeNull();
  });

  it("is told once, however often the plugin tries", async () => {
    render(<PluginWrote />);
    lacking(SETTINGS);
    await userEvent.click(screen.getByRole("button", { name: t("close") }));
    lacking(SETTINGS);
    expect(screen.queryByRole("status")).toBeNull();
  });

  it.each([
    { by: "nowhere", permission: "platform.wsl", ask: "never" } as Lacks,
    { ...GRANT, ask: "never" } as Lacks,
  ])("says nothing of %j, which the person cannot change", (lacks) => {
    render(<PluginWrote />);
    lacking(lacks);
    expect(screen.queryByRole("status")).toBeNull();
  });

  it("asks from its own button", async () => {
    standing.mockResolvedValue(null);
    folders.mockResolvedValue([{ folder: DOCUMENTS, ask: "now" }]);
    render(
      <>
        <PluginWrote />
        <PluginAsking />
      </>,
    );
    lacking(NOW);
    await userEvent.click(screen.getByRole("button", { name: t("pluginLacksAsk") }));
    await screen.findByRole("dialog");
    expect(screen.queryByText(fill("pluginLacks", "Acme"))).toBeNull();
    await press(t("pluginNeedsGo"));
    expect(knock).toHaveBeenCalledOnce();
  });
});

describe("the notice's button after a no", () => {
  it("asks again, because it is the person who wants it", async () => {
    standing.mockResolvedValue(NOW);
    folders.mockResolvedValue([{ folder: DOCUMENTS, ask: "now" }]);
    render(
      <>
        <PluginWrote />
        <PluginAsking />
      </>,
    );
    const said = ask();
    await screen.findByRole("dialog");
    await press(t("pluginTargetsNo"));
    await said;

    act(() => tellsLacking({ plugin: "acme", method: "x", option: "linked.read", lacks: NOW }));
    await userEvent.click(screen.getByRole("button", { name: t("pluginLacksAsk") }));
    expect(await screen.findByRole("dialog")).toBeTruthy();
    await press(t("pluginTargetsNo"));
  });
});

describe("what a call for permissions does not take", () => {
  it.each([CHECK_METHOD, REQUEST_METHOD])(
    "is refused by %s before anything is looked at",
    async (name) => {
      standing.mockClear();
      const { run } = asksPermissions("acme", { methods: {}, grants: new Map() })[name];

      await expect(run({ method: "linked.get", paths: ["a"] })).rejects.toMatchObject({
        code: "invalid",
      });
      expect(standing).not.toHaveBeenCalled();
    },
  );
});

describe("a change in the system's settings", () => {
  const status = () =>
    asksPermissions("acme", { methods: {}, grants: new Map() })[CHECK_METHOD].run({
      method: "linked.get",
    });

  it("is told to the plugin once the person comes back, and only then", async () => {
    const hear = vi.fn();
    const off = onChange("acme", hear);
    standing.mockResolvedValue(SETTINGS);
    await status();

    await lookAgain();
    expect(hear).not.toHaveBeenCalled();

    standing.mockResolvedValue(null);
    await lookAgain();
    await lookAgain();
    expect(hear).toHaveBeenCalledOnce();

    standing.mockResolvedValue(SETTINGS);
    await lookAgain();
    expect(hear).toHaveBeenCalledTimes(2);
    off();
  });

  it("is told to every page, whichever of them found out", async () => {
    const hear = vi.fn();
    const off = onChange("acme", hear);
    standing.mockResolvedValue(SETTINGS);
    await status();
    standing.mockResolvedValue(null);
    await status();
    expect(hear).toHaveBeenCalledOnce();
    await lookAgain();
    expect(hear).toHaveBeenCalledOnce();
    off();
  });

  it("is not looked for when the system never stood in the way", async () => {
    standing.mockResolvedValue(null);
    await status();
    standing.mockClear();
    await lookAgain();
    expect(standing).not.toHaveBeenCalled();
  });
});
