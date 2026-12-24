import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import { useAgentsWork } from "../plugins/agentsWork";
import { drawsMermaid, tistyDrawsMermaid, useTistyDrawsMermaid } from "../plugins/handed";
import { setOpen } from "../plugins/host";
import { useNativeBrain } from "../plugins/nativeBrain";
import { type Official, tellWent, useWent } from "../plugins/went";

vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  PLUGINS: true,
}));
vi.mock("../officialPlugins", () => ({ BRAINSTY_PLUGIN: true, AGENTS_PLUGIN: true }));

const drawing = (id: string): OpenPlugin => ({
  id,
  name: id,
  granted: ["ui.blocks"],
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [{ language: "mermaid", title: "Diagram", entry: "b.html" }],
  },
});

const tistysOwn: Record<Official, () => boolean> = {
  agents: useAgentsWork,
  brainsty: useNativeBrain,
  diagrams: useTistyDrawsMermaid,
  diary: () => !useWent("diary"),
  ideas: () => !useWent("ideas"),
};
const officials = Object.keys(tistysOwn) as Official[];

beforeEach(() => setOpen(null));
afterEach(() => {
  tellWent([]);
  setOpen(null);
});

describe.each(officials)("what %s does", (id) => {
  it("goes on by Tisty where its plugin cannot run, stopped or waits for an answer", () => {
    const { result } = renderHook(tistysOwn[id]);
    act(() => setOpen([]));
    expect(result.current).toBe(true);
  });

  it("goes with its plugin once the person turned it off, and only then", () => {
    const { result } = renderHook(tistysOwn[id]);
    act(() => {
      tellWent([id]);
      setOpen([]);
    });
    expect(result.current).toBe(false);

    act(() => tellWent(officials.filter((one) => one !== id)));
    expect(result.current).toBe(true);
  });
});

describe("who draws the diagrams", () => {
  it("is not said to be Tisty until the plugins are known", () => {
    expect([tistyDrawsMermaid(), drawsMermaid()]).toEqual([false, false]);
  });

  it("is Tisty from the moment its plugin stops, and the plugin again once it is back", () => {
    const { result } = renderHook(useTistyDrawsMermaid);
    act(() => setOpen([drawing("diagrams")]));
    expect([result.current, drawsMermaid()]).toEqual([false, true]);

    act(() => setOpen([]));
    expect([result.current, drawsMermaid()]).toEqual([true, true]);

    act(() => setOpen([drawing("diagrams")]));
    expect([result.current, drawsMermaid()]).toEqual([false, true]);
  });

  it("is the plugin the person chose, though Tisty's own stopped or went", () => {
    setOpen([drawing("acme-draws")]);
    expect([tistyDrawsMermaid(), drawsMermaid()]).toEqual([false, true]);
    tellWent(["diagrams"]);
    expect([tistyDrawsMermaid(), drawsMermaid()]).toEqual([false, true]);
  });

  it("is nobody while Tisty's own is open and left the fence to another that is closed", () => {
    const idle = drawing("diagrams");
    setOpen([{ ...idle, contributes: { ...idle.contributes, blocks: [] } } as OpenPlugin]);
    expect([tistyDrawsMermaid(), drawsMermaid()]).toEqual([false, false]);
  });
});
