import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const call = vi.hoisted(() => vi.fn());
vi.mock("../src/bridge", () => ({ call }));

import { recalled } from "../src/keeping";
import Legend, { LEGEND } from "../src/ui/brainsty/Legend";

const network = { nodes: [], edges: [] };
let into: HTMLElement;
let root: Root;
const drawn = async (left: string | null) => {
  call.mockResolvedValue(left);
  await recalled([LEGEND]);
  root = createRoot(into);
  await act(async () => root.render(<Legend network={network} groups={[]} />));
  return into.querySelector("button[aria-expanded]") as HTMLButtonElement;
};

beforeEach(() => {
  call.mockReset();
  into = document.createElement("div");
});
afterEach(() => act(async () => root.unmount()));

describe("the legend", () => {
  it("tells Tisty when it is opened and when it is folded", async () => {
    const turn = await drawn(null);
    expect(turn.getAttribute("aria-expanded")).toBe("false");
    await act(async () => turn.click());
    expect(turn.getAttribute("aria-expanded")).toBe("true");
    expect(call).toHaveBeenLastCalledWith("store.set", { key: LEGEND, value: "open" });
    await act(async () => turn.click());
    expect(call).toHaveBeenLastCalledWith("store.delete", { key: LEGEND });
  });

  it("starts open when the person left it open", async () => {
    expect((await drawn("open")).getAttribute("aria-expanded")).toBe("true");
  });
});
