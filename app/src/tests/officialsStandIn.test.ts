import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useAgentsWork } from "../plugins/agentsWork";
import { setOpen } from "../plugins/host";
import { type Official, tellWent, useWent } from "../plugins/went";
import { useBrainRow } from "../plugins/whereabouts";

vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  PLUGINS: true,
}));
vi.mock("../officialPlugins", () => ({ AGENTS_PLUGIN: true }));

const tistysOwn: Partial<Record<Official, () => boolean>> = {
  agents: useAgentsWork,
  brainsty: useBrainRow,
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
    const { result } = renderHook(tistysOwn[id] as () => boolean);
    act(() => setOpen([]));
    expect(result.current).toBe(true);
  });

  it("goes with its plugin once the person turned it off, and only then", () => {
    const { result } = renderHook(tistysOwn[id] as () => boolean);
    act(() => {
      tellWent([id]);
      setOpen([]);
    });
    expect(result.current).toBe(false);

    act(() => tellWent(officials.filter((one) => one !== id)));
    expect(result.current).toBe(true);
  });
});
