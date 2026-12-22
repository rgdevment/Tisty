import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/plugins", () => ({
  pluginFoldersKept: vi.fn(),
  openFilesSettings: vi.fn(),
}));

import type { Listed } from "../api/pluginKeeping";
import { openFilesSettings, pluginFoldersKept } from "../api/plugins";
import { t } from "../locales";
import PluginSystem from "../ui/PluginSystem";

const folders = vi.mocked(pluginFoldersKept);
const settings = vi.mocked(openFilesSettings);
const listed: Listed = { community: false, safe: null, plugins: [] };
const failed = vi.fn();

const shown = () =>
  act(async () => {
    render(<PluginSystem id="acme" listed={listed} onFailed={failed} />);
  });
const button = () => screen.queryByRole("button", { name: t("pluginNeedsSystem") });

beforeEach(() => {
  folders.mockReset();
  settings.mockReset().mockResolvedValue(undefined);
  failed.mockReset();
});
afterEach(cleanup);

describe("what the system lets a plugin's Tisty into", () => {
  it("takes no room when the system keeps nothing of it", async () => {
    folders.mockResolvedValue([]);
    await shown();
    expect(document.querySelector("[data-system]")).toBeNull();
  });

  it("says how each folder stands, and that Tisty cannot take it away", async () => {
    folders.mockResolvedValue([
      { folder: "/Users/ana/Desktop", ask: "now" },
      { folder: "/Users/ana/Documents", ask: null },
      { folder: "/Users/ana/Downloads", ask: "settings" },
    ]);
    await shown();
    const said = document.querySelector("[data-system]")?.textContent;
    for (const word of [
      "pluginSystemWhy",
      "pluginSystemNow",
      "pluginSystemOpen",
      "pluginSystemSettings",
    ] as const)
      expect(said).toContain(t(word));
    await userEvent.click(button() as HTMLElement);
    expect(settings).toHaveBeenCalledOnce();
  });

  it.each(["now", "never"] as const)(
    "offers no settings of the system for a folder that is only %s",
    async (ask) => {
      folders.mockResolvedValue([{ folder: "C:/Users/ana/shut", ask }]);
      await shown();
      expect(document.querySelector("[data-system]")).not.toBeNull();
      expect(button()).toBeNull();
    },
  );

  it("looks again when the person comes back from the system's settings", async () => {
    folders.mockResolvedValue([{ folder: "/Users/ana/Documents", ask: "settings" }]);
    await shown();
    folders.mockResolvedValue([{ folder: "/Users/ana/Documents", ask: null }]);
    await act(async () => void window.dispatchEvent(new Event("focus")));
    expect(screen.queryByText(t("pluginSystemSettings"))).toBeNull();
    expect(screen.getByText(t("pluginSystemOpen"))).toBeTruthy();
  });

  it("says why when the system's settings do not open", async () => {
    folders.mockResolvedValue([{ folder: "/Users/ana/Documents", ask: null }]);
    settings.mockRejectedValue({ code: "cannotOpen" });
    await shown();
    await userEvent.click(button() as HTMLElement);
    expect(failed).toHaveBeenCalledWith({ code: "cannotOpen" });
  });
});
