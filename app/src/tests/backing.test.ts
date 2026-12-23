import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

type Hearing = (said: { payload: boolean }) => void;

const tauri = vi.hoisted(() => ({ listen: vi.fn(), invoke: vi.fn() }));

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({ listen: tauri.listen }),
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke: tauri.invoke }));

const root = document.documentElement;
const isBacked = () => root.hasAttribute("data-material");

let frames: FrameRequestCallback[] = [];
let heard: Hearing = () => {};
let answer: () => Promise<boolean>;
let atCover: boolean[] = [];
let offering: () => Promise<boolean>;
let backed: () => Promise<void>;
let materialHere: () => boolean;
let useMaterialHere: () => boolean;

const settle = async () => {
  for (let turn = 0; turn < 10; turn++) await Promise.resolve();
};

const frame = async () => {
  for (const one of frames.splice(0)) one(0);
  await settle();
};

const tell = (payload: boolean) => heard({ payload });

beforeEach(async () => {
  vi.resetModules();
  ({ backed, materialHere, useMaterialHere } = await import("../backing"));
  offering = () => Promise.resolve(true);
  frames = [];
  atCover = [];
  heard = () => {};
  answer = () => Promise.resolve(false);
  vi.stubGlobal("requestAnimationFrame", (then: FrameRequestCallback) => frames.push(then));
  tauri.listen.mockReset().mockImplementation((word: string, then: Hearing) => {
    if (word === "material") heard = then;
    return Promise.resolve(() => {});
  });
  tauri.invoke.mockReset().mockImplementation((command: string) => {
    if (command === "material_offered") return offering();
    if (command === "material_laid") return answer();
    if (command === "material_covered") atCover.push(isBacked());
    return Promise.resolve();
  });
});

afterEach(() => {
  root.removeAttribute("data-material");
  vi.unstubAllGlobals();
});

describe("the page over the system's material", () => {
  it("stays opaque until the core answers that it is laid", async () => {
    let say: (laid: boolean) => void = () => {};
    answer = () => new Promise((then) => (say = then));

    const asking = backed();
    await settle();
    expect(tauri.invoke).toHaveBeenCalledWith("material_laid");
    expect(isBacked()).toBe(false);

    say(true);
    await asking;
    expect(isBacked()).toBe(true);
  });

  it("neither listens nor asks where no material is offered", async () => {
    offering = () => Promise.resolve(false);

    await backed();

    expect(tauri.listen).not.toHaveBeenCalled();
    expect(tauri.invoke.mock.calls).toEqual([["material_offered"]]);
    expect(materialHere()).toBe(false);
    expect(isBacked()).toBe(false);
  });

  it("knows the material is here only once the core offers it", async () => {
    expect(materialHere()).toBe(false);

    await backed();

    expect(materialHere()).toBe(true);
  });

  it("tells what was drawn before the core answered that the material is here", async () => {
    const { result } = renderHook(() => useMaterialHere());
    expect(result.current).toBe(false);

    await act(() => backed());

    expect(result.current).toBe(true);
  });

  it("stays opaque when the offer cannot be asked", async () => {
    offering = () => Promise.reject(new Error("mute"));

    await expect(backed()).resolves.toBeUndefined();

    expect(tauri.listen).not.toHaveBeenCalled();
    expect(materialHere()).toBe(false);
    expect(isBacked()).toBe(false);
  });

  it("stays opaque when the core answers that nothing is laid", async () => {
    await backed();
    await frame();
    await frame();

    expect(isBacked()).toBe(false);
    expect(atCover).toEqual([]);
  });

  it("is opaque before it says so, two frames later", async () => {
    answer = () => Promise.resolve(true);
    await backed();

    tell(false);
    await settle();
    expect(isBacked()).toBe(false);
    expect(atCover).toEqual([]);

    await frame();
    expect(atCover).toEqual([]);

    await frame();
    expect(atCover).toEqual([false]);
  });

  it("says nothing when the material is laid again", async () => {
    await backed();

    tell(true);
    await frame();
    await frame();

    expect(isBacked()).toBe(true);
    expect(atCover).toEqual([]);
  });

  it("keeps what it was told over a stale first answer", async () => {
    let say: (laid: boolean) => void = () => {};
    answer = () => new Promise((then) => (say = then));

    const asking = backed();
    await settle();
    tell(false);
    say(true);
    await asking;

    expect(isBacked()).toBe(false);
  });

  it("stays opaque when it cannot listen", async () => {
    tauri.listen.mockImplementation(() => Promise.reject(new Error("deaf")));
    answer = () => Promise.resolve(true);

    await expect(backed()).resolves.toBeUndefined();

    expect(isBacked()).toBe(false);
  });

  it("goes back to opaque when the asking fails", async () => {
    let fail: (why: Error) => void = () => {};
    answer = () => new Promise((_, no) => (fail = no));

    const asking = backed();
    await settle();
    tell(true);
    expect(isBacked()).toBe(true);
    fail(new Error("mute"));

    await expect(asking).resolves.toBeUndefined();
    expect(isBacked()).toBe(false);
  });
});
