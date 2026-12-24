import { listen } from "@tauri-apps/api/event";
import { act, cleanup, render, screen } from "@testing-library/react";
import type { Lacks } from "tisty-api";
import { afterEach, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(async () => () => undefined),
  emit: vi.fn(async () => undefined),
}));
vi.mock("../api/plugins", async (original) => ({
  ...(await original<typeof import("../api/plugins")>()),
  pluginsOpen: vi.fn(),
  pluginStanding: vi.fn(),
}));

import { pluginStanding } from "../api/plugins";
import { setOpen } from "../plugins/host";
import { follows, forgetLacking, onChange } from "../plugins/lacking";
import PluginHost from "../plugins/PluginHost";

const OFF: Lacks = { by: "system", permission: "notifications", ask: "settings" };

afterEach(() => {
  cleanup();
  setOpen(null);
  forgetLacking();
});

it("tells a plugin the system let it once Tisty is in front, with the focus inside its frame", async () => {
  const acme = { id: "acme", name: "Acme", granted: [], contributes: {} };
  const open = [acme as unknown as OpenPlugin];
  render(
    <>
      <PluginHost load={async () => open} />
      <iframe title="Acme" />
    </>,
  );
  await act(async () => {});
  const heard = vi.fn();
  const off = onChange("acme", heard);
  follows("acme", "notices.show", undefined, OFF);
  vi.mocked(pluginStanding).mockResolvedValue(null);

  screen.getByTitle("Acme").focus();
  const back = vi.mocked(listen).mock.calls.filter(([word]) => word === "tauri://focus");
  expect(back).toHaveLength(1);
  await act(async () => back[0][1]({ event: "tauri://focus", id: 1, payload: null }));

  expect(pluginStanding).toHaveBeenCalledWith("acme", "notices.show", undefined);
  expect(heard).toHaveBeenCalledOnce();
  off();
});
