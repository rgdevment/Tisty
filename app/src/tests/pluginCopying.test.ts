import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/plugins", () => ({ pluginCall: vi.fn(), pluginCopy: vi.fn() }));
vi.mock("../api/app", () => ({ copied: vi.fn() }));
vi.mock("../api/pluginKeeping", () => ({ pluginConfigure: vi.fn() }));

import { copied } from "../api/app";
import { pluginCall, pluginCopy } from "../api/plugins";
import { BridgeRefusal } from "../plugins/bridge";
import { handOf, oneGesture } from "../plugins/gesture";
import { COPY_METHOD, copies, copyAskedOf, setOpener } from "../plugins/opening";

const call = vi.mocked(pluginCall);
const copy = vi.mocked(pluginCopy);
const link = vi.mocked(copied);

const SVG =
  '<svg xmlns="http://www.w3.org/2000/svg" width="100" height="50"><rect width="9"/></svg>';
const PNG = [137, 80, 78, 71];

const engine = {
  fail: false,
  noPen: false,
  noBlob: false,
  loaded: [] as string[],
  asked: [] as (string | undefined)[],
};

class Picture {
  onload: (() => void) | null = null;
  onerror: (() => void) | null = null;
  naturalWidth = 0;
  naturalHeight = 0;
  set src(value: string) {
    engine.loaded.push(value);
    queueMicrotask(() => {
      if (engine.fail) return this.onerror?.();
      this.naturalWidth = 100;
      this.naturalHeight = 50;
      this.onload?.();
    });
  }
}

beforeEach(() => {
  call.mockReset().mockResolvedValue({});
  copy.mockReset().mockResolvedValue(null);
  link.mockReset().mockResolvedValue(undefined);
  Object.assign(engine, { fail: false, noPen: false, noBlob: false, loaded: [], asked: [] });
  setOpener(() => ({
    read: ["tasks.get", "t1"],
    open: () => {},
    address: () => Promise.resolve("tisty://task?id=t1"),
  }));
  vi.stubGlobal("Image", Picture);
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation((() =>
    engine.noPen ? null : { fillRect: () => {}, drawImage: () => {} }) as never);
  vi.spyOn(HTMLCanvasElement.prototype, "toBlob").mockImplementation(((
    done: (blob: Blob | null) => void,
    type?: string,
  ) => {
    engine.asked.push(type);
    done(engine.noBlob ? null : ({ arrayBuffer: async () => new Uint8Array(PNG).buffer } as Blob));
  }) as never);
});

afterEach(() => {
  setOpener(null);
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

const run = (args: unknown, allowed: () => boolean = () => true, hand = handOf(() => true)) =>
  copies("my-plugin", allowed, hand)[COPY_METHOD].run(args);

const refusal = async (promise: Promise<unknown>) => {
  const refused = (await promise.catch((error) => error)) as BridgeRefusal;
  expect(refused).toBeInstanceOf(BridgeRefusal);
  return refused.code;
};

const pressed = () => {
  const hand = oneGesture();
  hand.made();
  return hand;
};

describe("what ui.copy is asked for", () => {
  it("is a task, a document, a text or an image, one at a time", () => {
    for (const asked of [{ task: "t1" }, { doc: "d1" }, { text: "a" }, { png: SVG }])
      expect(copyAskedOf(asked)).toEqual(asked);
  });

  it("is invalid with two keys, none, an empty text or a wrong type", async () => {
    for (const bad of [
      { text: "a", png: SVG },
      { png: SVG, text: "a" },
      { text: "a", task: "t1" },
      { task: "t1", text: "a" },
      { doc: "d1", png: SVG },
      { text: "a", extra: 1 },
      { html: "<b>a</b>" },
      {},
      { text: "" },
      { png: "" },
      { text: 1 },
      { text: null },
      { text: ["a"] },
      { png: PNG },
      "a",
      null,
      undefined,
    ]) {
      expect(await refusal(run(bad)), JSON.stringify(bad)).toBe("invalid");
    }
    expect(copy).not.toHaveBeenCalled();
    expect(link).not.toHaveBeenCalled();
    expect(engine.loaded).toEqual([]);
  });

  it("takes 900000 characters and refuses one more as too big", async () => {
    for (const key of ["text", "png"])
      expect(await refusal(run({ [key]: "x".repeat(900_001) }))).toBe("too-big");
    expect(copy).not.toHaveBeenCalled();
    expect(engine.loaded).toEqual([]);

    await expect(run({ text: "x".repeat(900_000) })).resolves.toBeNull();
    expect(copy).toHaveBeenCalledWith("my-plugin", { text: "x".repeat(900_000) });
  });

  it("spends no gesture on an ask that is invalid or too big", async () => {
    const hand = pressed();

    await refusal(run({ text: "" }, () => true, hand));
    await refusal(run({ text: "x".repeat(900_001) }, () => true, hand));

    await expect(run({ text: "a" }, () => true, hand)).resolves.toBeNull();
  });
});

describe("copying a text or an image", () => {
  it("hands Tisty the text as it is, and reads and opens nothing", async () => {
    await expect(run({ text: "á\t€\r\n<b>😀</b>" })).resolves.toBeNull();

    expect(copy).toHaveBeenCalledExactlyOnceWith("my-plugin", { text: "á\t€\r\n<b>😀</b>" });
    expect(call).not.toHaveBeenCalled();
    expect(link).not.toHaveBeenCalled();
  });

  it("paints the drawing as a png and hands Tisty its bytes", async () => {
    await expect(run({ png: SVG })).resolves.toBeNull();

    expect(engine.loaded[0]).toMatch(/^data:image\/svg\+xml;charset=utf-8,%3Csvg/);
    expect(engine.asked).toEqual(["image/png"]);
    expect(copy).toHaveBeenCalledExactlyOnceWith("my-plugin", { png: PNG });
    expect(link).not.toHaveBeenCalled();
  });

  it("refuses as invalid a drawing that is not one SVG that says its size", async () => {
    for (const png of ["not an image", "<svg", '<svg xmlns="http://www.w3.org/2000/svg"/>']) {
      expect(await refusal(run({ png })), png).toBe("invalid");
    }
    expect(engine.loaded).toEqual([]);
    expect(copy).not.toHaveBeenCalled();
  });

  it("refuses as invalid what the engine cannot paint", async () => {
    for (const broken of ["fail", "noPen", "noBlob"] as const) {
      Object.assign(engine, { fail: false, noPen: false, noBlob: false, [broken]: true });
      expect(await refusal(run({ png: SVG })), broken).toBe("invalid");
    }
    expect(copy).not.toHaveBeenCalled();
  });

  it("keeps the code Tisty refuses with and turns any other into failed", async () => {
    for (const code of ["stopped", "invalid", "busy", "too-big"]) {
      copy.mockRejectedValueOnce({ code });
      expect(await refusal(run({ text: "a" }))).toBe(code);
      copy.mockRejectedValueOnce({ code });
      expect(await refusal(run({ png: SVG }))).toBe(code);
    }
    for (const error of [
      { code: "denied" },
      { code: "failed" },
      { code: "internal" },
      new Error("boom"),
      null,
    ]) {
      copy.mockRejectedValueOnce(error);
      expect(await refusal(run({ text: "a" }))).toBe("failed");
    }
  });

  it("is denied without a press in its frame or once it is not allowed, and paints nothing", async () => {
    for (const asked of [{ text: "a" }, { png: SVG }]) {
      expect(
        await refusal(
          run(
            asked,
            () => true,
            handOf(() => false),
          ),
        ),
      ).toBe("denied");
      expect(await refusal(run(asked, () => false))).toBe("denied");
      expect(await refusal(run(asked, () => true, oneGesture()))).toBe("denied");
    }
    expect(copy).not.toHaveBeenCalled();
    expect(engine.loaded).toEqual([]);
  });

  it("spends one gesture, so a second text or image is denied", async () => {
    const hand = pressed();

    await run({ text: "a" }, () => true, hand);
    expect(await refusal(run({ text: "b" }, () => true, hand))).toBe("denied");
    expect(await refusal(run({ png: SVG }, () => true, hand))).toBe("denied");
    expect(copy).toHaveBeenCalledExactlyOnceWith("my-plugin", { text: "a" });

    hand.made();
    await run({ text: "c" }, () => true, hand);
    expect(copy).toHaveBeenCalledTimes(2);
  });

  it("shares that gesture with a link, whichever is asked first", async () => {
    const first = pressed();
    await run({ task: "t1" }, () => true, first);
    expect(await refusal(run({ text: "a" }, () => true, first))).toBe("denied");
    expect(link).toHaveBeenCalledExactlyOnceWith("tisty://task?id=t1");
    expect(copy).not.toHaveBeenCalled();

    const second = pressed();
    await run({ text: "a" }, () => true, second);
    await expect(run({ task: "t1" }, () => true, second)).resolves.toBeNull();
    expect(link).toHaveBeenCalledTimes(1);
    expect(copy).toHaveBeenCalledTimes(1);
  });
});
