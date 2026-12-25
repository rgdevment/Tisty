import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import type { Snapshot, Task } from "../core";
import { asideRoom, layoutOf } from "../layout";
import { t } from "../locales";
import { upcomingKept } from "../upcoming";

const report = {
  id: "01A",
  title: "write the report",
  status: "open",
  priority: "do",
  order: "a0",
  steps: [],
  log: [],
  volume: {},
} as unknown as Task;

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    if (["plugins_open", "officials_went", "plugin_captures", "plugin_runs"].includes(cmd))
      return Promise.resolve([]);
    switch (cmd) {
      case "settle_in":
        return Promise.resolve({ ran: false, brought: false, agrees: true });
      case "docs":
        return Promise.resolve({ folders: [], docs: [] });
      case "sync_state":
        return Promise.resolve({ asked: true });
      case "snapshot":
        return Promise.resolve({
          tasks: [report],
          lists: [],
          tags: [],
          counts: {},
          locale: "en",
        } as unknown as Snapshot);
      case "task_story":
        return Promise.resolve({ id: String(args?.id ?? ""), pages: [] });
      case "read":
        return Promise.resolve({
          title: String(args?.text ?? ""),
          tags: [],
          spans: [],
          offers: [],
        });
      case "owed":
      case "docs_with_task":
        return Promise.resolve([]);
      default:
        return Promise.resolve(args?.id === report.id ? report : undefined);
    }
  },
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: () => Promise.resolve(null),
  save: () => Promise.resolve(null),
  ask: () => Promise.resolve(true),
}));

vi.mock("@tauri-apps/api/webview", () => ({
  getCurrentWebview: () => ({ onDragDropEvent: () => Promise.resolve(() => {}) }),
}));

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    minimize: () => Promise.resolve(),
    toggleMaximize: () => Promise.resolve(),
    close: () => Promise.resolve(),
  }),
}));

Object.defineProperty(window, "innerWidth", { configurable: true, writable: true, value: 1440 });

beforeEach(() => {
  localStorage.clear();
  upcomingKept.put({ hidden: false });
});

const controls = () =>
  [t("asideShow"), t("asideHide"), t("closePanel")].flatMap((name) =>
    screen.queryAllByRole("button", { name }),
  );
const the = (name: string) => {
  expect(controls().map((one) => one.getAttribute("aria-label"))).toEqual([name]);
  return controls()[0];
};
const upcoming = () => screen.queryByRole("complementary", { name: t("upcoming") });
const kept = () => JSON.parse(localStorage.getItem("tisty.upcoming") ?? "{}");

const ready = async () => {
  render(<App />);
  await screen.findByText("write the report");
};

describe("the one button that shows, hides and closes what is on the right", () => {
  it("hides the upcoming panel and remembers it, then shows it again", async () => {
    await ready();
    expect(upcoming()).toBeTruthy();

    await userEvent.click(the(t("asideHide")));
    expect(upcoming()).toBeNull();
    expect(kept()).toEqual({ hidden: true });

    await userEvent.click(the(t("asideShow")));
    expect(upcoming()).toBeTruthy();
    expect(kept()).toEqual({ hidden: false });
  });

  it("closes an open task, which took the upcoming panel's place, and brings that back", async () => {
    await ready();

    await userEvent.click(screen.getByText("write the report"));
    await screen.findByRole("textbox", { name: "Title" });
    expect(upcoming()).toBeNull();
    const close = the(t("closePanel"));
    expect(close.getAttribute("aria-keyshortcuts")).toBe("Escape");

    await userEvent.click(close);

    await waitFor(() => expect(screen.queryByRole("textbox", { name: "Title" })).toBeNull());
    expect(upcoming()).toBeTruthy();
    the(t("asideHide"));
  });

  it("leaves a panel put away as it was once the task is closed", async () => {
    await ready();
    await userEvent.click(the(t("asideHide")));

    await userEvent.click(screen.getByText("write the report"));
    await screen.findByRole("textbox", { name: "Title" });
    await userEvent.click(the(t("closePanel")));

    await waitFor(() => expect(screen.queryByRole("textbox", { name: "Title" })).toBeNull());
    expect(upcoming()).toBeNull();
    the(t("asideShow"));
  });
});

describe("the room a rail put away asks for", () => {
  const laid = (hidden: boolean, open = false) =>
    layoutOf({
      chosen: { named: "tasks" },
      open,
      mode: "columns",
      tight: false,
      calm: true,
      side: "rail",
      hidden,
    });

  it("is the rail's width while it stands, and none once it is hidden", () => {
    const shown = laid(false);
    const from = 560 + asideRoom("rail");
    expect(asideRoom("rail")).toBe(68 + 2 * 12);
    expect(shown.upcoming).toBe(true);
    expect(shown.room).toBe(from);
    expect(shown.lane).toBe(`@min-[${from}px]:pr-[${asideRoom("rail")}px]`);
    expect(shown.corner).toBe(`right-3 @min-[${from}px]:right-[${asideRoom("rail")}px]`);

    const hidden = laid(true);
    expect(hidden).toMatchObject({ upcoming: false, room: 0, lane: "", corner: "right-3" });
  });

  it("still gives an open task its room, hidden or not", () => {
    for (const hidden of [false, true])
      expect(laid(hidden, true)).toMatchObject({
        upcoming: false,
        beside: true,
        room: 964,
        lane: "@min-[964px]:pr-[404px]",
      });
  });
});
