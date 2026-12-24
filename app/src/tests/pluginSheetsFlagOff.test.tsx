import { act, cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

const ipc = vi.hoisted(() => ({ calls: [] as string[] }));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    ipc.calls.push(cmd);
    return Promise.resolve(null);
  },
}));
vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  PICK_UP_AND_RELAY: false,
  PHONE_JOINING: false,
  PLUGINS: false,
}));

import { setOpen } from "../plugins/host";
import { useSheetHere } from "../plugins/sheets";

const scribe: OpenPlugin = {
  id: "scribe",
  name: "Scribe",
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [],
    sheets: [{ kind: "diary", entry: "diary.html", layout: "days" }],
  },
  granted: ["ui.sheets-others"],
};

let here: ReturnType<typeof useSheetHere> | undefined;
function Probe({ file, stamp }: { file: string; stamp: string }) {
  here = useSheetHere(file, stamp);
  return null;
}

afterEach(() => {
  cleanup();
  setOpen(null);
  ipc.calls = [];
});

describe("a document of the diary with the plugins flag off", () => {
  it("never asks for a sheet, though a plugin offers one", async () => {
    setOpen([scribe]);
    const view = render(<Probe file="diary-page.md" stamp="1" />);
    view.rerender(<Probe file="diary-page.md" stamp="2" />);
    await act(() => new Promise<void>((done) => setTimeout(done, 0)));

    expect(ipc.calls).not.toContain("plugin_sheet");
    expect(here?.mounted).toBeNull();
    expect(here?.waiting).toBe(false);
  });
});
