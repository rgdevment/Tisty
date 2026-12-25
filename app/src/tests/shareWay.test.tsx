import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import { copied } from "../core";
import { adopt, fill, t } from "../locales";
import { BridgeRefusal } from "../plugins/bridge";
import { setOpen } from "../plugins/host";
import { setProviders } from "../plugins/providing";
import { SHARE_METHODS } from "../plugins/sharing";
import ShareWay from "../ui/ShareWay";

const invoked = vi.hoisted(() => vi.fn());
const flags = vi.hoisted(() => ({ PLUGINS: true }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invoked }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: vi.fn(() => Promise.resolve()) }));
vi.mock("../featureFlags", async (original) => ({
  ...(await original<typeof import("../featureFlags")>()),
  get PLUGINS() {
    return flags.PLUGINS;
  },
}));
vi.mock("../core", async (original) => ({
  ...(await original<typeof import("../core")>()),
  copied: vi.fn(() => Promise.resolve()),
}));

const SENDER: OpenPlugin = {
  id: "sender-plugin",
  name: "Sender",
  contributes: { commands: [], views: [], bars: [], blocks: [] },
  granted: ["share.provider"],
};
const LINK = "https://a.example.com/s1";
const HELD = { plugin: "sender-plugin", share: "s1", link: LINK };
const NONE = { plugins: [], usual: null, withFolio: false, keptFromPlugins: false, held: null };
const ONE = { ...NONE, plugins: ["sender-plugin"] };
const PARCEL = {
  doc: "4nnctnme-0341",
  plugin: "sender-plugin",
  hosts: ["a.example.com"],
  title: "Trip",
  text: "# Trip\n\nhello",
  share: null,
  stays: { pictures: 0, files: 0, pages: 0, languages: 0 },
  secrets: [],
};

const answering = (answers: Record<string, unknown>) =>
  invoked.mockImplementation((command: string) => {
    if (command === "folio_sharing_now")
      return Promise.resolve({ state: "closed", site: "tisty.cl" });
    if (!(command in answers)) return Promise.reject({ code: "internal" });
    const answer = answers[command];
    return answer instanceof Error
      ? Promise.reject({ code: answer.message })
      : Promise.resolve(answer);
  });

const asked = (command: string) => invoked.mock.calls.filter(([one]) => one === command);

const plugged = (reply: unknown) => {
  const call = vi.fn((_method: string, _args?: unknown) =>
    reply instanceof Error ? Promise.reject(reply) : Promise.resolve(reply),
  );
  setProviders((id) =>
    id === SENDER.id
      ? {
          id,
          bridge: {
            call,
            stop: vi.fn(),
            stopped: false,
            heard: true,
            usedAt: Number.NEGATIVE_INFINITY,
          },
        }
      : undefined,
  );
  return call;
};

const shown = () => {
  const said = { onError: vi.fn(), onClose: vi.fn(), onShared: vi.fn() };
  render(<ShareWay doc="d1" title="Trip" {...said} />);
  return said;
};

const press = (name: string) => userEvent.click(screen.getByRole("button", { name }));
const found = (name: string) => screen.findByRole("button", { name });

beforeEach(() => {
  invoked.mockReset();
  vi.mocked(copied).mockClear();
  flags.PLUGINS = true;
  adopt("en");
  setOpen([SENDER]);
});
afterEach(() => {
  cleanup();
  setOpen(null);
  setProviders(null);
});

describe("choosing what to share with", () => {
  it("goes straight to Folio when no plugin shares and none was chosen", async () => {
    answering({ doc_share_ways: NONE });
    shown();
    expect(await screen.findByText(t("shareClosedTitle"))).toBeTruthy();
    expect(screen.queryByText(t("shareWayWith"))).toBeNull();
  });

  it("asks for no way with the plugins flag off", async () => {
    flags.PLUGINS = false;
    answering({});
    shown();
    expect(await screen.findByText(t("shareClosedTitle"))).toBeTruthy();
    expect(asked("doc_share_ways")).toHaveLength(0);
  });

  it("leaves with Folio what plugins may not take, whatever was chosen", async () => {
    answering({ doc_share_ways: { ...ONE, usual: "sender-plugin", keptFromPlugins: true } });
    shown();
    expect(await screen.findByText(t("shareClosedTitle"))).toBeTruthy();
    expect(asked("doc_share_parcel")).toHaveLength(0);
  });

  it("can stop what a plugin holds once plugins may not take it, but never send it again", async () => {
    plugged(null);
    answering({ doc_share_ways: { ...ONE, keptFromPlugins: true, held: HELD } });
    shown();
    await found(t("shareStop"));
    expect(screen.queryByRole("button", { name: t("shareWayAgain") })).toBeNull();
  });

  it("leaves with Folio what Folio holds, whatever was chosen", async () => {
    answering({ doc_share_ways: { ...ONE, usual: "sender-plugin", withFolio: true } });
    shown();
    expect(await screen.findByText(t("shareClosedTitle"))).toBeTruthy();
  });

  it("offers Folio first and picked, and asks Folio nothing until it is the one", async () => {
    answering({ doc_share_ways: ONE, share_way_chosen: null });
    shown();
    await found(t("shareWayGo"));
    const [folio, sender] = screen.getAllByRole("radio") as HTMLInputElement[];
    expect(folio.checked).toBe(true);
    expect(sender.checked).toBe(false);
    expect(asked("folio_sharing_now")).toHaveLength(0);

    await press(t("shareWayGo"));
    expect(await screen.findByText(t("shareClosedTitle"))).toBeTruthy();
    expect(asked("share_way_chosen")).toEqual([["share_way_chosen", { plugin: null }]]);
  });

  it("says a chosen plugin is gone and waits for another pick, Folio among them", async () => {
    answering({ doc_share_ways: { ...NONE, usual: "gone-plugin" }, share_way_chosen: null });
    shown();
    expect(await screen.findByText(fill("shareWayGone", "gone-plugin"))).toBeTruthy();
    const go = (await found(t("shareWayGo"))) as HTMLButtonElement;
    expect(go.disabled).toBe(true);
    await userEvent.click(screen.getByRole("radio"));
    await press(t("shareWayGo"));
    expect(await screen.findByText(t("shareClosedTitle"))).toBeTruthy();
  });
});

describe("sharing through a plugin", () => {
  const picked = async (parcel: unknown = PARCEL, more: Record<string, unknown> = {}) => {
    answering({
      doc_share_ways: { ...ONE, usual: "sender-plugin" },
      share_way_chosen: null,
      doc_share_parcel: parcel,
      doc_shared_by_plugin: LINK,
      doc_share_let_go: null,
      ...more,
    });
    const said = shown();
    await found(t("shareWayGo"));
    await press(t("shareWayGo"));
    return said;
  };

  it("sends what was looked at, keeps the link in Rust, copies it, and never asks Folio", async () => {
    const call = plugged({ share: "s1", link: LINK });
    await picked();
    expect(await screen.findByText(fill("shareWayGoes", "Sender", "a.example.com"))).toBeTruthy();
    expect(call).not.toHaveBeenCalled();
    await press(t("shareGo"));

    expect(await screen.findByText(fill("shareWayHeld", "Sender"))).toBeTruthy();
    expect(call.mock.calls[0].slice(0, 2)).toEqual([
      SHARE_METHODS.create,
      { doc: "4nnctnme-0341", title: "Trip", text: PARCEL.text, ttlDays: 30 },
    ]);
    expect(asked("doc_shared_by_plugin")).toEqual([
      ["doc_shared_by_plugin", { id: "d1", ...HELD }],
    ]);
    expect(copied).toHaveBeenCalledWith(LINK);
    expect(asked("folio_sharing_now")).toHaveLength(0);
    expect(asked("folio_terms_standing")).toHaveLength(0);
  });

  it("warns of a secret and of what stays here before it sends", async () => {
    plugged({ share: "s1", link: LINK });
    await picked({
      ...PARCEL,
      stays: { pictures: 1, files: 0, pages: 0, languages: 0 },
      secrets: [{ named: "token", under: "Keys" }],
    });
    expect(await screen.findByText(t("shareSecrets"))).toBeTruthy();
    expect(screen.getByText(t("shareWayStays"))).toBeTruthy();
    expect(screen.getByRole("button", { name: t("shareGoAnyway") })).toBeTruthy();
  });

  it("says in Tisty's words why the plugin would not, and lets it be tried again", async () => {
    plugged(new BridgeRefusal("failed", { theirs: { message: "full", data: { kind: "quota" } } }));
    await picked();
    await found(t("shareGo"));
    await press(t("shareGo"));
    expect(await screen.findByText(fill("shareWaySaidQuota", "Sender"))).toBeTruthy();
    expect(asked("doc_shared_by_plugin")).toHaveLength(0);
    expect(screen.getByRole("button", { name: t("shareGo") })).toBeTruthy();
  });

  it("keeps nothing of a link that leads elsewhere", async () => {
    plugged({ share: "s1", link: "https://elsewhere.example.com/s1" });
    await picked();
    await found(t("shareGo"));
    await press(t("shareGo"));
    expect(await screen.findByText(fill("shareWaySaidNothing", "Sender"))).toBeTruthy();
    expect(asked("doc_shared_by_plugin")).toHaveLength(0);
  });

  it("takes a share back when its link could not be kept", async () => {
    const call = plugged({ share: "s1", link: LINK });
    const { onError } = await picked(PARCEL, {
      doc_shared_by_plugin: new Error("shareWayUnwritten"),
    });
    await found(t("shareGo"));
    await press(t("shareGo"));
    await waitFor(() => expect(onError).toHaveBeenCalledWith({ code: "shareWayUnwritten" }));
    expect(call.mock.calls.map(([method]) => method)).toEqual([
      SHARE_METHODS.create,
      SHARE_METHODS.delete,
    ]);
  });

  it("sends nothing when the plugin is not running", async () => {
    await picked();
    await found(t("shareGo"));
    await press(t("shareGo"));
    expect(await screen.findByText(t("shareWayUnavailable"))).toBeTruthy();
  });
});

describe("a document a plugin holds", () => {
  const held = (more: Record<string, unknown> = {}) =>
    answering({ doc_share_ways: { ...ONE, held: HELD }, doc_share_let_go: null, ...more });

  it("is sent again in the place of what it holds", async () => {
    const call = plugged({ share: "s1", link: LINK });
    held({ doc_share_parcel: { ...PARCEL, share: "s1" }, doc_shared_by_plugin: LINK });
    shown();
    await found(t("shareWayAgain"));
    await press(t("shareWayAgain"));
    await found(t("shareGo"));
    await press(t("shareGo"));
    expect(await screen.findByText(LINK)).toBeTruthy();
    expect(call.mock.calls[0][1]).toMatchObject({ share: "s1" });
  });

  it("has the earlier share stopped when sending again gave it another name", async () => {
    const call = plugged({ share: "s2", link: "https://a.example.com/s2" });
    held({
      doc_share_parcel: { ...PARCEL, share: "s1" },
      doc_shared_by_plugin: "https://a.example.com/s2",
    });
    shown();
    await found(t("shareWayAgain"));
    await press(t("shareWayAgain"));
    await found(t("shareGo"));
    await press(t("shareGo"));
    expect(await screen.findByText("https://a.example.com/s2")).toBeTruthy();
    expect(call.mock.calls[1].slice(0, 2)).toEqual([SHARE_METHODS.delete, { share: "s1" }]);
  });

  it("can be stopped, but not sent again, once Folio holds the document too", async () => {
    plugged(null);
    answering({ doc_share_ways: { ...ONE, withFolio: true, held: HELD }, doc_share_let_go: null });
    const { onClose } = shown();
    await found(t("shareStop"));
    expect(screen.queryByRole("button", { name: t("shareWayAgain") })).toBeNull();
    await press(t("shareStop"));
    await press(t("shareStop"));
    await waitFor(() => expect(onClose).toHaveBeenCalled());
    expect(asked("doc_share_let_go")).toHaveLength(1);
  });

  it("is let go only after the plugin stopped it", async () => {
    const call = plugged(null);
    held();
    const { onClose } = shown();
    await found(t("shareStop"));
    await press(t("shareStop"));
    expect(call).not.toHaveBeenCalled();
    await press(t("shareStop"));
    await waitFor(() => expect(onClose).toHaveBeenCalled());
    expect(call.mock.calls[0].slice(0, 2)).toEqual([SHARE_METHODS.delete, { share: "s1" }]);
    expect(asked("doc_share_let_go")).toHaveLength(1);
  });

  it("stays when the plugin does not stop it, and can then be forgotten", async () => {
    plugged(new Error("timeout"));
    held();
    const { onClose } = shown();
    await found(t("shareStop"));
    await press(t("shareStop"));
    await press(t("shareStop"));
    expect(await screen.findByText(fill("shareWaySaidNothing", "Sender"))).toBeTruthy();
    expect(asked("doc_share_let_go")).toHaveLength(0);
    await press(t("shareWayForget"));
    await waitFor(() => expect(onClose).toHaveBeenCalled());
    expect(asked("doc_share_let_go")).toHaveLength(1);
  });

  it("can only be forgotten when its plugin is gone", async () => {
    answering({ doc_share_ways: { ...NONE, held: HELD }, doc_share_let_go: null });
    shown();
    expect(await screen.findByText(fill("shareWayNotHere", "Sender"))).toBeTruthy();
    expect(screen.queryByRole("button", { name: t("shareWayAgain") })).toBeNull();
    expect(screen.queryByRole("button", { name: t("shareStop") })).toBeNull();
    expect(screen.getByRole("button", { name: t("shareWayForget") })).toBeTruthy();
  });
});
