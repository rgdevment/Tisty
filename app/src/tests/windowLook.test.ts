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

describe("Classic, which wears the tokens as they are", () => {
  const told = () => asked.invoke.mock.calls;
  const worn = async (kept?: unknown) => {
    const look = await fresh(kept);
    asked.invoke.mockResolvedValue(undefined);
    return { ...look, stop: look.followLook() };
  };

  it("drops the tone and brings the remembered one back", async () => {
    const { chooseLook, chooseTone, dressNow, toneOf, stop } = await worn();
    chooseTone("neutral");
    expect(root.dataset.tone).toBe("neutral");

    await chooseLook("classic");
    expect(root.hasAttribute("data-tone")).toBe(false);
    expect(toneOf(dressNow())).toBeNull();
    expect(dressNow().tone).toBe("neutral");

    await chooseLook("harmony");
    expect(root.dataset.tone).toBe("neutral");
    stop();
  });

  it("tells the core there is nothing to see through, and the page keeps the choice", async () => {
    const { chooseLook, dressNow, stop } = await worn();

    await chooseLook("classic");
    expect(told()).toEqual([["keep_translucent", { on: false }]]);
    expect(dressNow().translucent).toBe(true);
    expect(root.dataset.translucent).toBe("off");

    await chooseLook("serene");
    expect(told().slice(1)).toEqual([["keep_translucent", { on: true }]]);
    expect(root.dataset.translucent).toBe("on");

    await chooseLook("symmetry");
    expect(told()).toHaveLength(2);
    stop();
  });

  it("says nothing to the core for a person who had transparency off", async () => {
    const { chooseLook, dressNow, stop } = await worn({ translucent: false });
    await chooseLook("classic");
    await chooseLook("harmony");
    expect(told()).toEqual([]);
    expect(dressNow().translucent).toBe(false);
    stop();
  });

  it("keeps the choice when the core cannot be told on the way in", async () => {
    const { chooseLook, dressNow, stop } = await worn();
    asked.invoke.mockRejectedValueOnce(new Error("full"));
    await chooseLook("classic");
    expect(dressNow()).toMatchObject({ look: "classic", translucent: true });
    stop();
  });

  it("turns the knob off when the core cannot lay the material on the way out", async () => {
    const { chooseLook, dressNow, stop } = await worn();
    await chooseLook("classic");
    asked.invoke.mockRejectedValueOnce(new Error("full"));
    await chooseLook("harmony");
    expect(dressNow()).toMatchObject({ look: "harmony", translucent: false });
    expect(root.dataset.translucent).toBe("off");
    stop();
  });

  it("corrects a config left on at the start and keeps the page's choice", async () => {
    const { dressNow, translucencyMatched, stop } = await worn({ look: "classic" });
    asked.invoke.mockResolvedValueOnce({ translucent: true });
    await translucencyMatched();
    expect(told()[told().length - 1]).toEqual(["keep_translucent", { on: false }]);
    expect(dressNow().translucent).toBe(true);
    stop();
  });

  it("does not take a config that is off for the person's choice", async () => {
    const { dressNow, translucencyMatched, stop } = await worn({ look: "classic" });
    asked.invoke.mockResolvedValueOnce({ translucent: false });
    await translucencyMatched();
    expect(told()).toHaveLength(1);
    expect(dressNow().translucent).toBe(true);
    stop();
  });
});
