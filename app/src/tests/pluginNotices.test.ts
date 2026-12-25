import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(async () => null),
  pluginCancel: vi.fn(async () => undefined),
  callToken: () => "token",
}));

import { pluginCall } from "../api/plugins";
import { focusTo } from "../focusing";
import { setOpen } from "../plugins/host";
import { NOTICE_METHOD, notices, openPressed } from "../plugins/noticing";
import { setOpener } from "../plugins/opening";

const call = vi.mocked(pluginCall);
const show = vi.fn();
const openedTask = vi.fn();

const hosted = (granted: string[]) =>
  setOpen([
    {
      id: "pomodoro",
      name: "Pomodoro",
      print: "p",
      granted,
      contributes: {
        commands: [],
        views: [{ id: "main", title: "Timer", icon: "page", entry: "view.html" }],
        bars: [],
        blocks: [],
      },
    } as unknown as OpenPlugin,
  ]);

beforeEach(() => {
  call.mockReset();
  call.mockResolvedValue(null);
  setOpener((asked) =>
    asked.kind === "task" ? { read: ["tasks.get", asked.id], open: openedTask } : undefined,
  );
});

afterEach(() => {
  focusTo(false);
  setOpen(null);
  setOpener(null);
  show.mockReset();
  openedTask.mockReset();
});

describe("a plugin's notice", () => {
  it("goes to Rust under its own permission and says it was shown", async () => {
    const method = notices("pomodoro")[NOTICE_METHOD];
    expect(method.permission).toBe("notices.show");
    await expect(method.run({ text: "Break" })).resolves.toEqual({ shown: true });
    expect(call).toHaveBeenCalledWith("pomodoro", "notices.show", { text: "Break" }, "token");
  });

  it("is not shown, nor asked of Rust, while the person is in focus mode", async () => {
    focusTo(true);
    const said = notices("pomodoro")[NOTICE_METHOD].run({ text: "Break" });
    await expect(said).resolves.toEqual({ shown: false });
    expect(call).not.toHaveBeenCalled();
  });
});

describe("a press on it", () => {
  it("opens a view of its own, and none it does not have", async () => {
    hosted(["notices.show", "ui.views"]);
    await openPressed("pomodoro", { kind: "view", id: "main" }, show);
    expect(show).toHaveBeenCalledWith("pomodoro", "main");
    show.mockReset();
    await openPressed("pomodoro", { kind: "view", id: "other" }, show);
    expect(show).not.toHaveBeenCalled();
  });

  it("opens a task the plugin still reads", async () => {
    hosted(["notices.show", "ui.open"]);
    await openPressed("pomodoro", { kind: "task", id: "t1" }, show);
    expect(openedTask).toHaveBeenCalledOnce();
  });

  it("opens no task Rust no longer lets it read", async () => {
    hosted(["notices.show", "ui.open"]);
    call.mockRejectedValue("denied");
    await openPressed("pomodoro", { kind: "task", id: "t1" }, show);
    expect(openedTask).not.toHaveBeenCalled();
  });

  it.each([
    ["without ui.open", ["notices.show"]],
    ["once notices were taken back", ["ui.open"]],
  ])("opens no task %s", async (_, granted) => {
    hosted(granted);
    await openPressed("pomodoro", { kind: "task", id: "t1" }, show);
    expect(openedTask).not.toHaveBeenCalled();
  });

  it("opens nothing for a plugin turned off since, or with nothing to open", async () => {
    setOpen([]);
    await openPressed("pomodoro", { kind: "view", id: "main" }, show);
    hosted(["notices.show", "ui.views"]);
    await openPressed("pomodoro", null, show);
    expect(show).not.toHaveBeenCalled();
  });
});
