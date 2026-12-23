import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const asked = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: asked.invoke,
  convertFileSrc: (at: string) => at,
}));

const KEY = "tisty.windowLook";
const root = document.documentElement;

const fresh = async (kept?: unknown) => {
  localStorage.clear();
  if (kept !== undefined) localStorage.setItem(KEY, JSON.stringify(kept));
  vi.resetModules();
  return import("../windowLook");
};

beforeEach(() => {
  asked.invoke.mockReset();
});
afterEach(() => {
  localStorage.clear();
  for (const name of ["look", "tone", "rightBar", "translucent"]) delete root.dataset[name];
});

describe("what the window wears", () => {
  it("opens in harmony, cool, with tabs on the right and the desktop showing through", async () => {
    const { followLook } = await fresh();
    const stop = followLook();
    expect({ ...root.dataset }).toMatchObject({
      look: "harmony",
      tone: "cool",
      rightBar: "tabs",
      translucent: "on",
    });
    stop();
  });

  it("lets each look bring its own tone until the person picks one, which then stays", async () => {
    const { chooseLook, chooseTone, followLook } = await fresh();
    const stop = followLook();
    chooseLook("serene");
    expect(root.dataset.tone).toBe("warm");
    chooseLook("symmetry");
    expect(root.dataset.tone).toBe("neutral");
    chooseTone("cool");
    chooseLook("serene");
    expect(root.dataset.tone).toBe("cool");
    chooseTone(null);
    expect(root.dataset.tone).toBe("warm");
    stop();
  });

  it("keeps the rest of what is chosen when one of them is not a value it knows", async () => {
    const { dressNow } = await fresh({ look: "aurora", tone: "warm", rightBar: 3 });
    expect(dressNow()).toEqual({
      look: "harmony",
      tone: "warm",
      rightBar: "tabs",
      translucent: true,
    });
  });

  it("follows what another window chose", async () => {
    const { followLook } = await fresh();
    const stop = followLook();
    localStorage.setItem(KEY, JSON.stringify({ look: "serene" }));
    window.dispatchEvent(new StorageEvent("storage", { key: KEY }));
    expect(root.dataset.look).toBe("serene");
    stop();
  });
});

describe("transparency, which Rust reads before there is a page", () => {
  it("changes here only once it is kept there", async () => {
    const { chooseTranslucent, dressNow } = await fresh();
    asked.invoke.mockRejectedValueOnce(new Error("full"));
    await expect(chooseTranslucent(false)).rejects.toThrow("full");
    expect(dressNow().translucent).toBe(true);

    asked.invoke.mockResolvedValueOnce(false);
    await chooseTranslucent(false);
    expect(asked.invoke).toHaveBeenLastCalledWith("keep_translucent", { on: false });
    expect(dressNow().translucent).toBe(false);
  });

  it("takes what the config says at the start, and keeps its own when nobody answers", async () => {
    const { dressNow, translucencyMatched } = await fresh();
    asked.invoke.mockResolvedValueOnce({ translucent: false });
    await translucencyMatched();
    expect(dressNow().translucent).toBe(false);

    asked.invoke.mockRejectedValueOnce(new Error("gone"));
    await translucencyMatched();
    expect(dressNow().translucent).toBe(false);
  });
});
