import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import Quick from "../Quick";

vi.mock("../featureFlags", async (original) => ({
  ...(await original<typeof import("../featureFlags")>()),
  PLUGINS: false,
}));

const ipc = vi.hoisted(() => ({ calls: [] as string[] }));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    ipc.calls.push(cmd);
    if (cmd === "snapshot") {
      return Promise.resolve({ tasks: [], lists: [], tags: [], counts: {}, locale: "en" });
    }
    if (cmd === "plugin_captures") {
      return Promise.resolve([
        {
          plugin: "notebook",
          name: "Notebook",
          official: false,
          captures: [{ id: "note", title: "Jot", icon: "pencil", hint: "Say it", to: "x" }],
          locales: {},
        },
      ]);
    }
    return Promise.resolve(cmd === "shortcut" ? "Ctrl+Shift+Space" : null);
  },
}));

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    label: "quick",
    hide: () => Promise.resolve(),
    onFocusChanged: () => Promise.resolve(() => {}),
  }),
}));

vi.mock("@tauri-apps/api/event", () => ({
  emit: () => Promise.resolve(),
  listen: () => Promise.resolve(() => {}),
}));

beforeEach(() => {
  ipc.calls = [];
  localStorage.clear();
});

describe("the quick capture with the plugins flag off", () => {
  it("never asks for the modes plugins add and shows the three of today", async () => {
    render(<Quick />);
    await screen.findByRole("textbox");
    await screen.findByText("Ctrl+Shift+Space");

    expect(ipc.calls).not.toContain("plugin_captures");
    const modes = screen
      .getAllByRole("button")
      .filter((one) => one.hasAttribute("aria-pressed"))
      .map((one) => one.textContent);
    expect(modes).toEqual(["Task", "Idea", "Diary"]);
    expect(screen.queryByText("Jot")).toBeNull();
  });
});
