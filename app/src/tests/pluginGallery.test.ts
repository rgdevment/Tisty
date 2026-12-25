import type { BlockDrawArgs } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

const settings: ((said: { payload: string }) => void)[] = [];
vi.mock("../api/events", async (original) => ({
  ...(await original<typeof import("../api/events")>()),
  onTold: (_: string, then: (said: { payload: string }) => void) => {
    settings.push(then);
    return Promise.resolve(() => {
      settings.splice(settings.indexOf(then), 1);
    });
  },
}));
vi.mock("../api/plugins", () => ({ pluginCall: vi.fn().mockResolvedValue({}) }));

const mounts: { stopped: boolean; into: HTMLElement; stop: () => void }[] = [];
let openAtOnce = 0;
let mostAtOnce = 0;
let asked: BlockDrawArgs[] = [];
let draw: (about: BlockDrawArgs) => Promise<unknown>;
let failMount = false;

vi.mock("../plugins/frame", () => ({
  mountPlugin: (into: HTMLElement) => {
    if (failMount) throw new Error("cannot mount");
    const frame = into.ownerDocument.createElement("iframe");
    into.append(frame);
    const one = { stopped: false, into, stop: () => {} };
    mounts.push(one);
    openAtOnce += 1;
    mostAtOnce = Math.max(mostAtOnce, openAtOnce);
    const stop = () => {
      if (one.stopped) return;
      one.stopped = true;
      openAtOnce -= 1;
    };
    one.stop = stop;
    const call = async (_: string, about: BlockDrawArgs) => {
      if (one.stopped) throw new BridgeRefusal("stopped");
      asked.push(about);
      return draw(about);
    };
    const bridge = {
      call,
      stop,
      get stopped() {
        return one.stopped;
      },
    };
    return { frame, bridge, stop };
  },
}));

import { BridgeRefusal } from "../plugins/bridge";
import { forgetPictures, galleryOf, LINGERS_MS, type Wanted } from "../plugins/gallery";
import { tellsChange } from "../plugins/lacking";
import type { Picture, Pictured } from "../plugins/pictures";

const svg = (inside = "") =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 20">${inside}</svg>`;
const words = async (about: BlockDrawArgs) => ({ svg: svg(`<text>${about.source}</text>`) });

let serial = 0;
const by = (print?: string, id = `gallery-${serial}`): Pictured => ({
  plugin: {
    id,
    name: id,
    granted: ["ui.blocks"],
    ...(print ? { print } : {}),
    contributes: { commands: [], views: [], bars: [], blocks: [] },
  } as OpenPlugin,
  page: "picture.html",
  title: "Chart",
});

const gallery = () => galleryOf(document);
const flush = () => vi.advanceTimersByTimeAsync(0);
const ask = (source: string, more: Partial<Wanted> = {}) => {
  const got: (Picture | null)[] = [];
  const cancel = gallery().ask({
    by: by(),
    block: { language: "chart", source },
    width: 600,
    near: () => true,
    done: (one) => got.push(one),
    ...more,
  });
  return { got, cancel };
};
const held = () => {
  const answers: ((said: unknown) => void)[] = [];
  draw = () => new Promise((done) => answers.push(done));
  return answers;
};

beforeEach(() => {
  vi.useFakeTimers();
  serial += 1;
  forgetPictures(`gallery-${serial}`);
  mounts.length = 0;
  asked = [];
  openAtOnce = 0;
  mostAtOnce = 0;
  failMount = false;
  draw = words;
});
afterEach(async () => {
  await vi.advanceTimersByTimeAsync(LINGERS_MS * 2);
  document.documentElement.className = "";
  document.documentElement.removeAttribute("style");
  document.body.innerHTML = "";
});

describe("drawing the blocks of a page as pictures", () => {
  it("draws them in turn in one unseen frame, the near ones first", async () => {
    const far = ask("far", { near: () => false });
    const near = ask("near");
    await flush();
    expect(asked.map((one) => one.source)).toEqual(["near", "far"]);
    expect(mounts).toHaveLength(1);
    expect(mostAtOnce).toBe(1);
    expect([far.got.length, near.got.length]).toEqual([1, 1]);
  });

  it("asks for no second drawing while one is still being made", async () => {
    const answers = held();
    ask("a");
    ask("b");
    await flush();
    expect(asked).toHaveLength(1);
    answers[0]({ svg: svg() });
    await flush();
    expect(asked).toHaveLength(2);
    expect(mounts).toHaveLength(1);
  });

  it("closes the unseen frame a while after nothing waits, and keeps it for words that come sooner", async () => {
    ask("a");
    await flush();
    await vi.advanceTimersByTimeAsync(LINGERS_MS - 1);
    expect(mounts[0].stopped).toBe(false);
    ask("b");
    await flush();
    await vi.advanceTimersByTimeAsync(LINGERS_MS - 1);
    expect(mounts).toHaveLength(1);
    expect(mounts[0].stopped).toBe(false);
    await vi.advanceTimersByTimeAsync(1);
    expect(mounts[0].stopped).toBe(true);
    expect(mounts[0].into.isConnected).toBe(false);
  });

  it("hands over a drawing with no script and no address outside, and leaves the page no img", async () => {
    draw = async () => ({
      svg: svg(
        '<script>alert(1)</script><image href="https://out.example/a.png"/><a href="https://out.example"><rect width="1" onclick="x()"/></a><style>@import url(https://out.example/a.css);</style>',
      ),
    });
    const one = ask("a");
    await flush();
    const said = one.got[0]?.svg ?? "";
    expect(said).toContain("<rect");
    expect(said).not.toMatch(/script|onclick|out\.example/);
    expect(document.querySelectorAll("img")).toHaveLength(0);
  });

  it.each([
    ["negative", -1, undefined],
    ["not a number", Number.NaN, undefined],
    ["past what a page holds", 201, undefined],
    ["words", "40", undefined],
    ["as much as a page holds", 200, 200],
  ])("takes the room a plugin asks above, %s", async (_, above, taken) => {
    draw = async () => ({ svg: svg(), above });
    const one = ask("a");
    await flush();
    expect(one.got[0]?.above).toBe(taken);
  });

  it("answers null for a drawing that needs foreign parts, and keeps none", async () => {
    draw = async () => ({ svg: svg("<foreignObject><div/></foreignObject>") });
    const first = ask("a");
    await flush();
    ask("a");
    await flush();
    expect(first.got).toEqual([null]);
    expect(asked).toHaveLength(2);
  });

  it("gives what was already drawn at once, with no frame opened for it", async () => {
    ask("a");
    await flush();
    await vi.advanceTimersByTimeAsync(LINGERS_MS);
    const again = ask("a");
    expect(again.got).toHaveLength(1);
    await flush();
    expect(mounts).toHaveLength(1);
    expect(asked).toHaveLength(1);
  });

  it("draws again for another width, look, language or print of the plugin", async () => {
    ask("a");
    await flush();
    ask("a", { width: 700 });
    await flush();
    document.documentElement.classList.add("dark");
    ask("a");
    await flush();
    ask("a", { block: { language: "plot", source: "a" } });
    await flush();
    ask("a", { by: by("two") });
    await flush();
    expect(asked).toHaveLength(5);
    expect(asked[2].dark).toBe(true);
  });

  it("does not answer for one no longer wanted", async () => {
    const answers = held();
    const first = ask("a");
    const second = ask("b");
    second.cancel();
    await flush();
    first.cancel();
    answers[0]({ svg: svg() });
    await flush();
    expect(first.got).toEqual([]);
    expect(second.got).toEqual([]);
    expect(asked).toHaveLength(1);
  });
});

describe("a plugin that cannot draw", () => {
  it("answers null for a block it refuses and goes on in the same frame", async () => {
    draw = async (about) => {
      if (about.source === "no") throw new BridgeRefusal("failed");
      return words(about);
    };
    const no = ask("no");
    const yes = ask("yes");
    await flush();
    expect(no.got).toEqual([null]);
    expect(yes.got[0]?.svg).toContain("yes");
    expect(mounts).toHaveLength(1);
  });

  it("closes a silent frame and opens another for the next block", async () => {
    draw = async (about) => {
      if (about.source === "late") throw new BridgeRefusal("timeout");
      return words(about);
    };
    const late = ask("late");
    const next = ask("next");
    await flush();
    expect(late.got).toEqual([null]);
    expect(next.got[0]?.svg).toContain("next");
    expect(mounts.map((one) => one.stopped)).toEqual([true, false]);
    expect(mostAtOnce).toBe(1);
  });

  it("stops the rest waiting after two silences in a row, and tries again for later ones", async () => {
    draw = async () => {
      throw new BridgeRefusal("timeout");
    };
    const all = ["a", "b", "c", "d"].map((source) => ask(source));
    await flush();
    expect(all.map((one) => one.got)).toEqual([[null], [null], [null], [null]]);
    expect(asked).toHaveLength(2);
    draw = words;
    const later = ask("e");
    await flush();
    expect(later.got[0]?.svg).toContain("e");
  });

  it("opens another frame when the one it had was stopped from outside", async () => {
    ask("a");
    await flush();
    mounts[0].stop();
    const next = ask("b");
    await flush();
    expect(next.got[0]?.svg).toContain("b");
    expect(mounts).toHaveLength(2);
  });

  it("says a block went unanswered only when its page was silent, not when it refused", async () => {
    const unanswered: Record<string, boolean | undefined> = {};
    draw = async (about) => {
      throw new BridgeRefusal(about.source === "no" ? "failed" : "timeout");
    };
    for (const source of ["no", "late", "later", "left"])
      ask(source, {
        done: (_, silent) => {
          unanswered[source] = silent;
        },
      });
    await flush();
    expect(unanswered).toEqual({ no: false, late: true, later: true, left: true });
  });

  it("answers null for each when its frame cannot be mounted", async () => {
    failMount = true;
    const all = ["a", "b", "c"].map((source) => ask(source));
    await flush();
    expect(all.map((one) => one.got)).toEqual([[null], [null], [null]]);
  });

  it("goes on drawing the blocks after one whose hearer throws twice", async () => {
    const rejected: unknown[] = [];
    const heard = (reason: unknown) => rejected.push(reason);
    process.on("unhandledRejection", heard);
    ask("a", {
      done: () => {
        throw new Error("the block could not take it");
      },
    });
    const next = ask("b");
    await flush();
    vi.useRealTimers();
    await new Promise((done) => setTimeout(done, 20));
    vi.useFakeTimers();
    process.off("unhandledRejection", heard);
    expect(next.got).toHaveLength(1);
    expect(rejected).toEqual([]);
  });
});

describe("what makes a picture old", () => {
  const watched = () => {
    const again = vi.fn();
    const off = gallery().watch(by().plugin, again);
    return { again, off };
  };

  it("draws again in a new frame, as large as the text, once the text size changes", async () => {
    const { again, off } = watched();
    ask("same");
    await flush();
    document.documentElement.style.zoom = "1.25";
    await flush();
    expect(again).toHaveBeenCalledOnce();
    ask("same");
    await flush();
    expect(asked).toHaveLength(2);
    expect(mounts.map((one) => one.stopped)).toEqual([true, false]);
    expect(mounts[1].into.style.zoom).toBe("1.25");
    off();
  });

  it("is heard when the page turns dark or its theme changes", async () => {
    const { again, off } = watched();
    document.documentElement.classList.add("dark");
    await flush();
    expect(again).toHaveBeenCalledTimes(1);
    document.documentElement.style.setProperty("--tisty-ink", "#123456");
    await flush();
    expect(again).toHaveBeenCalledTimes(2);
    off();
  });

  it.each([
    ["data", (id: string) => tellsChange(id)],
    [
      "settings",
      (id: string) => {
        for (const hear of settings) hear({ payload: id });
      },
    ],
  ])(
    "is heard when the plugin's %s change, and what was kept of it is dropped",
    async (_, change) => {
      ask("a");
      await flush();
      const { again, off } = watched();
      change(by().plugin.id);
      expect(again).toHaveBeenCalledTimes(1);
      ask("a");
      await flush();
      expect(asked).toHaveLength(2);
      off();
    },
  );

  it("is heard no more once nothing watches", async () => {
    const { again, off } = watched();
    off();
    tellsChange(by().plugin.id);
    document.documentElement.classList.add("dark");
    await flush();
    expect(again).not.toHaveBeenCalled();
    expect(settings).toHaveLength(0);
  });

  it("does not keep a drawing made before the plugin's data changed", async () => {
    const answers = held();
    const { off } = watched();
    const old = ask("a");
    await flush();
    tellsChange(by().plugin.id);
    old.cancel();
    const fresh = ask("a");
    answers[0]({ svg: svg("<text>old</text>") });
    await flush();
    answers[1]?.({ svg: svg("<text>new</text>") });
    await flush();
    expect(fresh.got[0]?.svg).toContain("new");
    off();
  });
});
