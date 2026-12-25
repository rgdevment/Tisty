import type { BlockDrawArgs } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

vi.mock("../api/plugins", () => ({ pluginCall: vi.fn().mockResolvedValue({}) }));
let markedBox = "0 0 40 20";
let measured = false;
let finding: Promise<void> | undefined;
vi.mock("../plugins/drawnWords", async (original) => {
  const real = await original<typeof import("../plugins/drawnWords")>();
  return {
    ...real,
    marksOn: async (...asked: Parameters<typeof real.marksOn>) => {
      if (measured) return real.marksOn(...asked);
      await finding;
      return {
        svg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 20"/>',
        viewBox: markedBox,
        here: { x: 0.5, y: 0.5, width: 0.1, height: 0.1 },
      };
    },
  };
});

type Method = { run(args: unknown): Promise<unknown> };
type Mount = {
  page: string;
  into: HTMLElement;
  frame: HTMLIFrameElement;
  wiring: {
    methods: Record<string, Method>;
    onActed?: (walking?: boolean) => void;
    onMoved?: () => void;
    onStopped?: () => void;
  };
  bridge: { stopped: boolean; call: ReturnType<typeof vi.fn>; stop: () => void };
};
let mounts: Mount[] = [];
let asked: BlockDrawArgs[] = [];
let draw: (about: BlockDrawArgs) => Promise<unknown>;
let refusesLive = false;

vi.mock("../plugins/keyed", async (whole) => ({
  ...(await whole<typeof import("../plugins/keyed")>()),
  pointsAt: vi.fn(),
}));
vi.mock("../plugins/frame", () => ({
  mountPlugin: (into: HTMLElement, plugin: { page: string }, wiring: Mount["wiring"]) => {
    if (refusesLive && plugin.page === "block") throw new Error("cannot mount");
    const frame = into.ownerDocument.createElement("iframe");
    into.append(frame);
    const bridge = {
      stopped: false,
      call: vi.fn(async (_: string, about: BlockDrawArgs) => {
        if (plugin.page !== "block-picture") return null;
        asked.push(about);
        return draw(about);
      }),
      stop: () => {},
    };
    const stop = () => {
      if (bridge.stopped) return;
      bridge.stopped = true;
      frame.remove();
      wiring.onStopped?.();
    };
    bridge.stop = stop;
    mounts.push({ page: plugin.page, into, frame, wiring, bridge });
    return { frame, bridge, stop };
  },
}));

import {
  BLOCK_DRAWN,
  blockChanged,
  blockMarked,
  blockRevealed,
  blockShot,
  blockWords,
  pluginBlocks,
  pluginBlocksAgain,
} from "../plugins/blocks";
import { BridgeRefusal } from "../plugins/bridge";
import { forgetPictures, LINGERS_MS } from "../plugins/gallery";
import { pointsAt } from "../plugins/keyed";
import { tellsChange } from "../plugins/lacking";
import { DWELLS_MS, RESTS_MS, STAYS_MS } from "../plugins/pictureBlock";
import { pageSeeker } from "../ui/pageSeeking";
import type { Lending } from "../ui/widgeting";

const svg = (inside = "") =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 20">${inside}</svg>`;
const words = async (about: BlockDrawArgs) => ({ svg: svg(`<text>${about.source}</text>`) });

let serial = 0;
const plugin = (picture: string | null): OpenPlugin => ({
  id: `picture-${serial}`,
  name: "charts",
  granted: ["ui.blocks"],
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [
      { language: "chart", title: "Chart", entry: "b.html", ...(picture ? { picture } : {}) },
    ],
  },
});

let pageWide = 600;
let stands = 100;
let wordAt = 0;
let resizes: { heard: () => void; on: Element[] }[] = [];
let sights: { heard: (all: { isIntersecting: boolean }[]) => void; on: Element[] }[] = [];

class Sizes {
  one: (typeof resizes)[number];
  constructor(heard: () => void) {
    this.one = { heard, on: [] };
    resizes.push(this.one);
  }
  observe(of: Element) {
    this.one.on.push(of);
  }
  disconnect() {
    this.one.on.length = 0;
  }
}
class Sights {
  one: (typeof sights)[number];
  constructor(heard: (typeof sights)[number]["heard"]) {
    this.one = { heard, on: [] };
    sights.push(this.one);
  }
  observe(of: Element) {
    this.one.on.push(of);
  }
  disconnect() {
    this.one.on.length = 0;
  }
}
const observe = (name: string, value: unknown) =>
  Object.defineProperty(document.defaultView as object, name, {
    configurable: true,
    writable: true,
    value,
  });

const flush = () => vi.advanceTimersByTimeAsync(0);
const pass = (ms: number) => vi.advanceTimersByTimeAsync(ms);

let lent: Lending[] = [];
const drawnOn = async (sources: string[] = ["a"], picture: string | null = "p.html") => {
  document.body.innerHTML = `<button id="before"></button>${sources
    .map(
      (source) =>
        `<figure class="code"><pre><code class="language-chart">${source}</code></pre></figure>`,
    )
    .join("")}<button id="after"></button>`;
  lent = pluginBlocks(document, [plugin(picture)]);
  await flush();
  return Array.from(document.querySelectorAll<HTMLElement>("figure.plugin-block"));
};
const hostIn = (figure: HTMLElement) =>
  figure.querySelector(".plugin-block-picture") as HTMLElement;
const imageIn = (figure: HTMLElement) => hostIn(figure).shadowRoot?.querySelector("img");
const codeIn = (figure: HTMLElement) => hostIn(figure).shadowRoot?.querySelector("pre");
const live = () => mounts.filter((one) => one.page === "block");
const hidden = () => mounts.filter((one) => one.page === "block-picture");
const liveOf = (figure: HTMLElement) => live().find((one) => one.into === figure) as Mount;
const point = (figure: HTMLElement, type: "pointerenter" | "pointermove" | "pointerleave") =>
  figure.dispatchEvent(Object.assign(new MouseEvent(type), { pointerType: "mouse" }));
const reach = async (figure: HTMLElement) => {
  point(figure, "pointerenter");
  point(figure, "pointermove");
  await pass(DWELLS_MS);
  point(figure, "pointerleave");
};
const press = (figure: HTMLElement) => figure.dispatchEvent(new MouseEvent("pointerdown"));
const release = (type: string) =>
  document.body.dispatchEvent(new MouseEvent(type, { bubbles: true }));
const getsOf = async (one: Mount) =>
  ((await one.wiring.methods["block.get"].run(undefined)) as { source: string }).source;
const tells = (one: Mount, inside = "<text>live</text>") =>
  one.wiring.methods["block.setDrawing"].run({ svg: svg(inside) });
const sizes = (one: Mount, height: number) => one.wiring.methods["block.resize"].run({ height });
const relay = async (figure: HTMLElement, height = 100) => {
  const one = liveOf(figure);
  await tells(one);
  await sizes(one, height);
  return one;
};
const opened = async (figure: HTMLElement) => {
  await reach(figure);
  return relay(figure);
};
const isFront = (figure: HTMLElement) => hostIn(figure).style.display === "none";
const seen = (figure: HTMLElement, isIntersecting: boolean) => {
  for (const one of sights) if (one.on.includes(figure)) one.heard([{ isIntersecting }]);
};
const widen = async (figure: HTMLElement, width: number) => {
  pageWide = width;
  for (const one of resizes) if (one.on.includes(figure)) one.heard();
  await pass(300);
};
const tab = (shiftKey = false) =>
  document.body.dispatchEvent(
    new KeyboardEvent("keydown", { key: "Tab", shiftKey, bubbles: true }),
  );
const held = () => {
  const answers: ((said: unknown) => void)[] = [];
  draw = () => new Promise((done) => answers.push(done));
  return answers;
};

beforeEach(() => {
  vi.useFakeTimers();
  vi.mocked(pointsAt).mockClear();
  serial += 1;
  forgetPictures(`picture-${serial}`);
  mounts = [];
  asked = [];
  resizes = [];
  sights = [];
  refusesLive = false;
  draw = words;
  pageWide = 600;
  stands = 100;
  wordAt = 0;
  markedBox = "0 0 40 20";
  measured = false;
  finding = undefined;
  observe("ResizeObserver", Sizes);
  observe("IntersectionObserver", undefined);
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(function (this: Element) {
    const marking = (this.getRootNode() as ShadowRoot).host?.className === "plugin-block-marks";
    const word = marking && (this as HTMLElement).style.left.endsWith("%");
    const sheet = marking && this.parentNode === this.getRootNode();
    if (word) {
      const zoom = Number(document.documentElement.style.zoom || 1);
      const scrolled = this.parentElement?.parentElement?.scrollLeft ?? 0;
      const left = (wordAt - scrolled) * zoom;
      return { left, right: left + 10 * zoom, width: 10 * zoom, height: 10 } as DOMRect;
    }
    const width = this.matches("figure") || sheet ? pageWide : 0;
    const height = this.matches(".plugin-block-picture") ? stands : 0;
    return { x: 0, y: 0, top: 0, left: 0, right: width, bottom: 10, width, height } as DOMRect;
  });
});
afterEach(async () => {
  for (const one of lent) one.drop();
  lent = [];
  await pass(LINGERS_MS * 2);
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  document.documentElement.className = "";
  document.documentElement.removeAttribute("style");
  document.body.innerHTML = "";
});
const watchSights = () => observe("IntersectionObserver", Sights);

describe("a block whose plugin draws its picture", () => {
  it("shows the picture of each with one unseen frame and no live one", async () => {
    const figures = await drawnOn(["a", "b"]);
    expect(hidden()).toHaveLength(1);
    expect(live()).toHaveLength(0);
    expect(asked.map((one) => one.source)).toEqual(["a", "b"]);
    expect(figures.map((one) => imageIn(one)?.alt)).toEqual(["a", "b"]);
    expect(hostIn(figures[0]).getAttribute("aria-label")).toBe("Chart");
    expect(document.querySelectorAll("img")).toHaveLength(0);
  });

  it("tells the page it is drawn, with its words and its image, before any live frame", async () => {
    const heard = vi.fn();
    document.addEventListener(BLOCK_DRAWN, heard);
    const [figure] = await drawnOn();
    expect(figure.classList.contains("shows")).toBe(true);
    expect(figure.classList.contains("drawn")).toBe(true);
    expect(blockWords(figure)).toEqual(["a"]);
    expect(blockShot(figure)).toMatch(/^data:image\/svg\+xml/);
    expect(heard).toHaveBeenCalledTimes(1);
    expect(live()).toHaveLength(0);
    document.removeEventListener(BLOCK_DRAWN, heard);
  });

  it("lays the sheet under the image it gives in the dark, not under the one shown", async () => {
    document.documentElement.classList.add("dark");
    document.documentElement.style.setProperty("--tisty-sheet", "#101010");
    const [figure] = await drawnOn();
    expect(decodeURIComponent(blockShot(figure) ?? "")).toContain('fill="#101010"');
    expect(imageIn(figure)).not.toBeNull();
    expect(decodeURIComponent(imageIn(figure)?.src ?? "")).not.toContain("#101010");
  });

  it("opens the live frame of one whose drawing needs foreign parts", async () => {
    draw = async () => ({ svg: svg("<foreignObject><div/></foreignObject>") });
    const [figure] = await drawnOn();
    expect(imageIn(figure)).toBeNull();
    expect(codeIn(figure)?.textContent).toBe("a");
    expect(live()).toHaveLength(1);
  });

  it("opens as usual the frame of a plugin that draws no pictures", async () => {
    const [figure] = await drawnOn(["a"], null);
    expect(hidden()).toHaveLength(0);
    expect(live()).toHaveLength(1);
    expect(hostIn(figure)).toBeNull();
  });
});

describe("a picture that would be old", () => {
  it("is asked again when the words change", async () => {
    const [figure] = await drawnOn();
    blockChanged(figure, "new");
    await flush();
    expect(asked.map((one) => one.source)).toEqual(["a", "new"]);
    expect(imageIn(figure)?.alt).toBe("new");
  });

  it("is asked again when the theme turns dark, and for another theme style", async () => {
    await drawnOn();
    document.documentElement.classList.add("dark");
    await flush();
    document.documentElement.style.setProperty("--tisty-ink", "#123456");
    await flush();
    expect(asked.map((one) => one.dark)).toEqual([false, true, true]);
  });

  it("is asked again when the page's width changes", async () => {
    const [figure] = await drawnOn();
    await widen(figure, 480);
    expect(asked.map((one) => one.width)).toEqual([600, 480]);
  });

  it("is not asked again when its drawing only reaches into the margin", async () => {
    const [figure] = await drawnOn();
    figure.style.marginLeft = figure.style.marginRight = "-30px";

    await widen(figure, 660);

    expect(asked.map((one) => one.width)).toEqual([600]);
  });

  it("is asked once the block gets a width, having had none", async () => {
    pageWide = 0;
    const [figure] = await drawnOn();
    expect(asked).toHaveLength(0);
    await widen(figure, 500);
    expect(asked.map((one) => one.width)).toEqual([500]);
  });

  it("is asked again when the plugin's data changes", async () => {
    await drawnOn();
    tellsChange(`picture-${serial}`);
    await flush();
    expect(asked).toHaveLength(2);
  });

  it("is never the answer that arrives late for words since changed", async () => {
    const answers = held();
    const [figure] = await drawnOn();
    blockChanged(figure, "new");
    answers[0]({ svg: svg("<text>old</text>") });
    await flush();
    expect(imageIn(figure)).toBeNull();
    answers[1]({ svg: svg("<text>new</text>") });
    await flush();
    expect(imageIn(figure)?.alt).toBe("new");
  });
});

describe("a plugin that fails to draw a block", () => {
  beforeEach(() => {
    draw = async () => {
      throw new BridgeRefusal("failed");
    };
  });

  it("shows the words and opens the live frame at once where sight is not watched", async () => {
    const [figure] = await drawnOn();
    expect(codeIn(figure)?.textContent).toBe("a");
    expect(figure.classList.contains("shows")).toBe(true);
    expect(figure.classList.contains("drawn")).toBe(false);
    expect(blockWords(figure)).toEqual(["a"]);
    expect(live()).toHaveLength(1);
  });

  it("opens the live frame only once the block is in sight", async () => {
    watchSights();
    const [figure] = await drawnOn();
    expect(codeIn(figure)).not.toBeNull();
    expect(live()).toHaveLength(0);
    seen(figure, true);
    expect(live()).toHaveLength(1);
    await pass(RESTS_MS * 3);
    expect(liveOf(figure).bridge.stopped).toBe(false);
  });

  const enter = (figure: HTMLElement, pointerType: string) =>
    figure.dispatchEvent(Object.assign(new MouseEvent("pointerenter"), { pointerType }));

  it("tells the frame that comes to the front under a mouse at rest, and when the mouse leaves", async () => {
    const [figure] = await drawnOn();
    enter(figure, "mouse");
    await pass(STAYS_MS);
    const { frame } = await relay(figure);
    expect(isFront(figure)).toBe(true);
    expect(vi.mocked(pointsAt).mock.calls).toEqual([[frame, true]]);

    point(figure, "pointerleave");
    expect(pointsAt).toHaveBeenLastCalledWith(frame, false);
  });

  it("tells nothing of a finger, nor of a mouse gone before the frame is there", async () => {
    const [figure, other] = await drawnOn(["a", "b"]);
    enter(figure, "touch");
    press(figure);
    release("pointerup");
    await pass(600);
    await relay(figure);
    expect(isFront(figure)).toBe(true);

    await opened(other);
    expect(isFront(other)).toBe(true);
    expect(pointsAt).not.toHaveBeenCalled();
  });

  it("does not break the page when the live frame cannot be mounted either", async () => {
    refusesLive = true;
    const rejected: unknown[] = [];
    const heard = (reason: unknown) => rejected.push(reason);
    process.on("unhandledRejection", heard);
    const figures = await drawnOn(["a", "b"]);
    vi.useRealTimers();
    await new Promise((done) => setTimeout(done, 20));
    vi.useFakeTimers();
    process.off("unhandledRejection", heard);
    expect(figures.map((one) => codeIn(one)?.textContent)).toEqual(["a", "b"]);
    expect(rejected).toEqual([]);
  });
});

describe("opening the live frame behind the picture", () => {
  it("stays behind, inert and unseen, until it has said its drawing and its height", async () => {
    const [figure] = await drawnOn();
    await reach(figure);
    const one = liveOf(figure);
    expect(one.frame.inert).toBe(true);
    expect(one.frame.style.opacity).toBe("0");
    expect(one.frame.style.position).toBe("absolute");
    await tells(one);
    expect(isFront(figure)).toBe(false);
    await sizes(one, 150);
    await pass(119);
    expect(isFront(figure)).toBe(false);
    await pass(1);
    expect(isFront(figure)).toBe(true);
    expect(one.frame.inert).toBe(false);
    expect(one.frame.style.opacity).toBe("");
    expect(one.frame.style.height).toBe("150px");
  });

  it("waits for the last height, and takes the place only once", async () => {
    const [figure] = await drawnOn();
    hostIn(figure).focus();
    const one = liveOf(figure);
    const focused = vi.spyOn(one.frame, "focus");
    await sizes(one, 32);
    await tells(one);
    await pass(60);
    await sizes(one, 300);
    await pass(119);
    expect(isFront(figure)).toBe(false);
    await pass(2_000);
    expect(isFront(figure)).toBe(true);
    expect(one.frame.style.height).toBe("300px");
    expect(focused).toHaveBeenCalledTimes(1);
  });

  it("gives a second frame its own wait when the first stopped before saying its drawing", async () => {
    const [figure] = await drawnOn();
    await reach(figure);
    await sizes(liveOf(figure), 100);
    await pass(500);
    liveOf(figure).bridge.stop();
    await reach(figure);
    const second = live()[1];
    await sizes(second, 100);
    await pass(1_499);
    expect(isFront(figure)).toBe(false);
    await pass(1);
    expect(isFront(figure)).toBe(true);
  });

  it("leaves the picture in place when the frame cannot be mounted", async () => {
    const [figure] = await drawnOn();
    refusesLive = true;
    await reach(figure);
    expect(live()).toHaveLength(0);
    expect(imageIn(figure)).not.toBeNull();
    expect(isFront(figure)).toBe(false);
    refusesLive = false;
    await reach(figure);
    expect(live()).toHaveLength(1);
  });

  it("takes the picture's place after a while when it says its height and no drawing", async () => {
    const [figure] = await drawnOn();
    await reach(figure);
    await sizes(liveOf(figure), 100);
    await pass(1_499);
    expect(isFront(figure)).toBe(false);
    await pass(1);
    expect(isFront(figure)).toBe(true);
  });

  it("keeps the picture's very height when its own rounds to the same", async () => {
    stands = 100.4;
    const [figure] = await drawnOn();
    await reach(figure);
    const one = await relay(figure, 101);
    expect(isFront(figure)).toBe(true);
    expect(one.frame.style.height).toBe("100.4px");
  });

  it("opens one only, however it is reached", async () => {
    const [figure] = await drawnOn();
    await reach(figure);
    await reach(figure);
    hostIn(figure).focus();
    expect(live()).toHaveLength(1);
  });
});

describe("a pointer over a block", () => {
  it("opens nothing when it only crosses", async () => {
    const [figure] = await drawnOn();
    point(figure, "pointerenter");
    point(figure, "pointermove");
    await pass(39);
    point(figure, "pointerleave");
    await pass(1_000);
    expect(live()).toHaveLength(0);
  });

  it("opens the frame soon once it moves inside, however much it moves", async () => {
    const [figure] = await drawnOn();
    point(figure, "pointerenter");
    point(figure, "pointermove");
    await pass(DWELLS_MS - 10);
    point(figure, "pointermove");
    await pass(9);
    expect(live()).toHaveLength(0);
    await pass(1);
    expect(live()).toHaveLength(1);
  });

  it("waits longer for one the page brought under it while it stood still", async () => {
    const [figure] = await drawnOn();
    point(figure, "pointerenter");
    await pass(249);
    expect(live()).toHaveLength(0);
    await pass(1);
    expect(live()).toHaveLength(1);
  });

  it("opens nothing for one that crosses it at once, however much it moves", async () => {
    const [figure] = await drawnOn();
    point(figure, "pointerenter");
    for (let step = 0; step < 9; step += 1) {
      point(figure, "pointermove");
      await pass(DWELLS_MS / 10);
    }
    point(figure, "pointerleave");
    await pass(1_000);
    expect(live()).toHaveLength(0);
  });

  it("starts again each time it comes back in", async () => {
    const [figure] = await drawnOn();
    point(figure, "pointerenter");
    point(figure, "pointermove");
    point(figure, "pointerleave");
    point(figure, "pointerenter");
    await pass(100);
    expect(live()).toHaveLength(0);
    point(figure, "pointermove");
    await pass(DWELLS_MS);
    expect(live()).toHaveLength(1);
  });
});

describe("the one live frame lent to the pointer", () => {
  it.each([
    ["the pointer reaches", reach],
    ["the person presses", async (figure: HTMLElement) => void press(figure)],
  ])("closes the other when %s another block", async (_, reaches) => {
    const [first, second] = await drawnOn(["a", "b"]);
    const one = await opened(first);
    await reaches(second);
    expect(one.bridge.stopped).toBe(true);
    expect(isFront(first)).toBe(false);
    expect(liveOf(second).bridge.stopped).toBe(false);
  });

  it.each([
    ["has the focus", async (_: HTMLElement, one: Mount) => one.frame.focus()],
    ["was touched", async (_: HTMLElement, one: Mount) => one.wiring.onActed?.()],
    ["was scrolled", async (_: HTMLElement, one: Mount) => one.wiring.onMoved?.()],
    ["has its words being written", async (figure: HTMLElement) => blockChanged(figure, "new")],
    [
      "awaits a fresh picture",
      async (figure: HTMLElement) => {
        held();
        await widen(figure, 480);
      },
    ],
  ])("keeps the one that %s, and closes the idle one", async (_, holds) => {
    const [first, second, third] = await drawnOn(["a", "b", "c"]);
    const kept = await opened(first);
    await holds(first, kept);
    const idle = await opened(second);
    await reach(third);
    expect(kept.bridge.stopped).toBe(false);
    expect(idle.bridge.stopped).toBe(true);
  });

  it("keeps the one in sight with no drawing, and closes the idle one", async () => {
    draw = async (about) => {
      if (about.source === "a") throw new BridgeRefusal("failed");
      return words(about);
    };
    const [first, second, third] = await drawnOn(["a", "b", "c"]);
    const idle = await opened(second);
    await reach(third);
    expect(liveOf(first).bridge.stopped).toBe(false);
    expect(idle.bridge.stopped).toBe(true);
  });

  it("keeps the one the keyboard just reached, while it is still opening", async () => {
    const [first, second] = await drawnOn(["a", "b"]);
    hostIn(first).focus();
    await reach(second);
    expect(isFront(first)).toBe(false);
    expect(liveOf(first).bridge.stopped).toBe(false);
  });

  it("closes none when the focus or Tab opens a neighbour", async () => {
    const [first, second, third] = await drawnOn(["a", "b", "c"]);
    const one = await opened(first);
    hostIn(second).focus();
    tab();
    expect(one.bridge.stopped).toBe(false);
    expect(live().map((each) => each.into)).toEqual([first, second, third]);
    expect(live().every((each) => !each.bridge.stopped)).toBe(true);
  });
});

describe("a press on a block while its frame opens", () => {
  it.each(["pointerup", "pointercancel"])(
    "keeps the picture until a while after %s",
    async (type) => {
      const [figure] = await drawnOn();
      press(figure);
      await relay(figure);
      await pass(2_000);
      expect(isFront(figure)).toBe(false);
      release(type);
      await pass(499);
      expect(isFront(figure)).toBe(false);
      await pass(1);
      expect(isFront(figure)).toBe(true);
    },
  );
});

describe("what a frame is opened with and leaves behind", () => {
  it("does not take the focus to the frame while the window has none", async () => {
    const [figure] = await drawnOn();
    hostIn(figure).focus();
    const one = liveOf(figure);
    const focused = vi.spyOn(one.frame, "focus");
    vi.spyOn(document, "hasFocus").mockReturnValue(false);
    await relay(figure);
    expect(isFront(figure)).toBe(true);
    expect(focused).not.toHaveBeenCalled();
  });

  it("opens over the words the block has now, told once and not as a change", async () => {
    const [figure] = await drawnOn();
    blockChanged(figure, "new");
    await flush();
    await reach(figure);
    const one = liveOf(figure);
    expect(await getsOf(one)).toBe("new");
    expect(one.bridge.call).not.toHaveBeenCalled();
    blockChanged(figure, "newer");
    expect(await getsOf(one)).toBe("newer");
  });

  it("measures in the page's own lengths when its text is zoomed", async () => {
    document.documentElement.style.zoom = "2";
    stands = 200;
    const [figure] = await drawnOn();
    expect(asked.map((one) => one.width)).toEqual([300]);
    await reach(figure);
    const one = liveOf(figure);
    expect(one.frame.style.height).toBe("100px");
    await relay(figure, 100);
    expect(isFront(figure)).toBe(true);
    expect(one.frame.style.height).toBe("100px");
  });

  it.each([
    ["another drawing", svg("<text>other</text>")],
    ["no drawing", null],
  ])("shows the picture again when a frame still behind said %s and closed", async (_, said) => {
    const [figure] = await drawnOn();
    await reach(figure);
    await liveOf(figure).wiring.methods["block.setDrawing"].run({ svg: said });
    await pass(RESTS_MS);
    expect(liveOf(figure).bridge.stopped).toBe(true);
    expect(figure.classList.contains("drawn")).toBe(true);
    expect(blockWords(figure)).toEqual(["a"]);
  });
});

describe("a block whose picture was never answered", () => {
  const again = () => {
    lent.push(...pluginBlocksAgain(document, [plugin("p.html")]));
    return flush();
  };
  const silent = (code: "timeout" | "failed") => {
    draw = async () => {
      throw new BridgeRefusal(code);
    };
  };

  it("is drawn anew when the plugins are looked at again", async () => {
    watchSights();
    silent("timeout");
    const [before] = await drawnOn();
    draw = words;
    await again();
    const after = document.querySelector("figure.plugin-block") as HTMLElement;
    expect(after).not.toBe(before);
    expect(imageIn(after)?.alt).toBe("a");
  });

  it.each([
    ["its plugin said it cannot draw it", "failed", false],
    ["its own frame is open", "timeout", true],
  ] as const)("is left as it stands when %s", async (_, code, sight) => {
    watchSights();
    silent(code);
    const [before] = await drawnOn();
    if (sight) seen(before, true);
    await again();
    expect(document.querySelector("figure.plugin-block")).toBe(before);
    expect(asked).toHaveLength(1);
  });
});

describe("a live frame that rests", () => {
  const longAfter = async () => {
    await pass(RESTS_MS * 3);
  };

  it("closes and gives the picture back when nothing holds it", async () => {
    const [figure] = await drawnOn();
    const one = await opened(figure);
    await pass(RESTS_MS - 1);
    expect(one.bridge.stopped).toBe(false);
    await pass(1);
    expect(one.bridge.stopped).toBe(true);
    expect(isFront(figure)).toBe(false);
    expect(hostIn(figure).style.display).toBe("block");
    expect(decodeURIComponent(blockShot(figure) ?? "")).toContain(">a<");
  });

  it("hears the mouse gone by a move beside the block, when nothing told the block it was left", async () => {
    const [figure] = await drawnOn(["a"]);
    point(figure, "pointerenter");
    await pass(STAYS_MS);
    const { frame } = await relay(figure);
    expect(pointsAt).toHaveBeenLastCalledWith(frame, true);

    point(document.body, "pointermove");
    expect(pointsAt).toHaveBeenLastCalledWith(frame, false);
    await pass(RESTS_MS * 2);
    expect(isFront(figure)).toBe(false);
  });

  it("hears the mouse gone as it leaves the sheet straight from the block", async () => {
    const [figure] = await drawnOn(["a"]);
    point(figure, "pointerenter");
    await pass(STAYS_MS);
    const { frame } = await relay(figure);

    point(document.documentElement, "pointerleave");
    expect(pointsAt).toHaveBeenLastCalledWith(frame, false);
  });

  it("closes after a press that was handed to Tisty", async () => {
    const View = document.defaultView as Window & typeof globalThis;
    const Real = View.MouseEvent;
    const [figure] = await drawnOn();
    const one = await opened(figure);
    one.wiring.onActed?.();
    observe(
      "MouseEvent",
      class extends Real {
        constructor(type: string, init: MouseEventInit) {
          super(type, { ...init, view: null });
        }
      },
    );
    await one.wiring.methods["block.open"].run({ clicks: 1 });
    observe("MouseEvent", Real);
    await longAfter();
    expect(one.bridge.stopped).toBe(true);
  });

  it.each([
    ["the pointer is over it", (figure: HTMLElement) => point(figure, "pointerenter")],
    ["the person pressed in it", (_: HTMLElement, one: Mount) => one.wiring.onActed?.()],
    ["the person scrolled it", (_: HTMLElement, one: Mount) => one.wiring.onMoved?.()],
    ["it has the focus", (_: HTMLElement, one: Mount) => one.frame.focus()],
    ["its code is being written", (figure: HTMLElement) => blockChanged(figure, "new")],
  ])("stays while %s", async (_, holds) => {
    const [figure] = await drawnOn();
    const one = await opened(figure);
    holds(figure, one);
    await longAfter();
    expect(one.bridge.stopped).toBe(false);
  });

  it("closes once the words are written back as they were", async () => {
    const [figure] = await drawnOn();
    const one = await opened(figure);
    blockChanged(figure, "new");
    await flush();
    blockChanged(figure, "a");
    await longAfter();
    expect(one.bridge.stopped).toBe(true);
  });

  it("stays while the new picture has not arrived", async () => {
    const [figure] = await drawnOn();
    const one = await opened(figure);
    const answers = held();
    document.documentElement.classList.add("dark");
    await pass(RESTS_MS * 1.5);
    expect(one.bridge.stopped).toBe(false);
    answers[0]({ svg: svg("<text>night</text>") });
    await longAfter();
    expect(one.bridge.stopped).toBe(true);
    expect(imageIn(figure)?.alt).toBe("night");
  });

  it("closes the unseen frame a while after it has nothing to draw", async () => {
    await drawnOn();
    await pass(LINGERS_MS - 1);
    expect(hidden()[0].bridge.stopped).toBe(false);
    await pass(1);
    expect(hidden()[0].bridge.stopped).toBe(true);
  });
});

describe("the keyboard among blocks drawn as pictures", () => {
  it("opens the first from before them, and the next one from a picture", async () => {
    const [first, second, third] = await drawnOn(["a", "b", "c"]);
    document.getElementById("before")?.focus();
    tab();
    expect(live().map((one) => one.into)).toEqual([first]);
    hostIn(second).focus();
    tab();
    expect(live().map((one) => one.into)).toContain(third);
  });

  it("opens the one before it with Shift and Tab, never itself again", async () => {
    const [first, second] = await drawnOn(["a", "b"]);
    hostIn(second).focus();
    tab(true);
    expect(live().map((one) => one.into)).toEqual([second, first]);
  });

  it("opens the last from after them with Shift and Tab", async () => {
    const [, last] = await drawnOn(["a", "b"]);
    document.getElementById("after")?.focus();
    tab(true);
    expect(live().map((one) => one.into)).toEqual([last]);
  });

  it("moves the focus from the picture to the frame that takes its place", async () => {
    const [figure] = await drawnOn();
    hostIn(figure).focus();
    const one = await relay(figure);
    expect(document.activeElement).toBe(one.frame);
  });

  it("opens both neighbours while Tab walks inside a frame, which still rests after", async () => {
    const [first, second, third] = await drawnOn(["a", "b", "c"]);
    const one = await opened(second);
    const { acting } = one.wiring as { acting?: () => boolean };
    expect(acting?.()).toBe(false);
    one.wiring.onActed?.(true);
    expect(acting?.()).toBe(true);
    expect(live().map((each) => each.into)).toEqual([second, third, first]);
    await pass(RESTS_MS);
    expect(one.bridge.stopped).toBe(true);
  });
});

describe("a picture block let go", () => {
  it("closes its frames and leaves no timer nor observer", async () => {
    watchSights();
    const [figure] = await drawnOn();
    seen(figure, true);
    const one = await opened(figure);
    point(figure, "pointerenter");
    for (const each of lent) each.drop();
    expect(one.bridge.stopped).toBe(true);
    await pass(LINGERS_MS);
    expect(vi.getTimerCount()).toBe(0);
    expect([...resizes, ...sights].flatMap((each) => each.on)).toEqual([]);
    tellsChange(`picture-${serial}`);
    tab();
    await flush();
    expect(asked).toHaveLength(1);
    expect(live()).toHaveLength(1);
  });
});

const SPOT = { label: 0, from: 0, to: 1 };
const seek = async (figure: HTMLElement) => {
  blockMarked(figure, [SPOT], SPOT);
  await flush();
};
const layerIn = (figure: HTMLElement) => figure.querySelector<HTMLElement>(".plugin-block-marks");
const scrolls = (one: Element) => {
  Object.defineProperty(one, "scrollLeft", { configurable: true, writable: true, value: 0 });
  return one as HTMLElement;
};

describe("the words marked over a block's picture", () => {
  it("lie in a layer over it that takes no press and no reader", async () => {
    const [figure] = await drawnOn();
    await seek(figure);
    const layer = layerIn(figure) as HTMLElement;
    expect(layer.style.pointerEvents).toBe("none");
    expect(layer.getAttribute("aria-hidden")).toBe("true");
    expect(layer.shadowRoot?.querySelector("img")).not.toBeNull();
    expect(figure.dataset.sought).toBeUndefined();
    expect(document.querySelectorAll("img")).toHaveLength(0);
  });

  it("stay marked when the frame takes the picture's place", async () => {
    const [figure] = await drawnOn();
    await seek(figure);
    await opened(figure);
    expect(isFront(figure)).toBe(true);
    expect(layerIn(figure)).not.toBeNull();
    expect(figure.dataset.sought).toBeUndefined();
  });

  it("give way to an outline once something scrolls inside the frame", async () => {
    const [figure] = await drawnOn();
    await seek(figure);
    const one = await opened(figure);
    one.wiring.onMoved?.();
    expect(layerIn(figure)).toBeNull();
    expect(figure.dataset.sought).toBe("here");
  });

  it("are an outline when the drawing of the moment is not the one the picture shows", async () => {
    markedBox = "0 0 99 99";
    const [figure] = await drawnOn();
    await seek(figure);
    expect(layerIn(figure)).toBeNull();
    expect(figure.dataset.sought).toBe("here");
  });

  it("keep the pointer from opening a frame that would hide a word out of sight, but not a press", async () => {
    wordAt = 5_000;
    const [figure] = await drawnOn();
    await seek(figure);
    point(figure, "pointerenter");
    point(figure, "pointermove");
    await pass(1_000);
    expect(live()).toHaveLength(0);
    expect(figure.dataset.sought).toBeUndefined();
    press(figure);
    await relay(figure);
    release("pointerup");
    await pass(500);
    expect(isFront(figure)).toBe(true);
    expect(figure.dataset.sought).toBe("here");
  });

  it("leave no layer nor outline once the search closes", async () => {
    const [figure] = await drawnOn();
    await seek(figure);
    await opened(figure);
    blockMarked(figure, []);
    expect(layerIn(figure)).toBeNull();
    expect(figure.dataset.sought).toBeUndefined();
  });

  it("scroll with the picture, and take it along to the word sought", async () => {
    const [figure] = await drawnOn();
    await seek(figure);
    const picture = scrolls(hostIn(figure).shadowRoot?.firstElementChild as Element);
    const over = scrolls(layerIn(figure)?.shadowRoot?.lastElementChild as Element);
    picture.scrollLeft = 30;
    picture.dispatchEvent(new Event("scroll"));
    expect(over.scrollLeft).toBe(30);
    over.scrollLeft = 70;
    blockRevealed(figure);
    expect(picture.scrollLeft).toBe(70);
  });

  it("count a word out of sight as out however the layer was scrolled and the page zoomed", async () => {
    document.documentElement.style.zoom = "2";
    const [figure] = await drawnOn();
    await seek(figure);
    const picture = scrolls(hostIn(figure).shadowRoot?.firstElementChild as Element);
    const over = scrolls(layerIn(figure)?.shadowRoot?.lastElementChild as Element);
    picture.scrollLeft = 200;
    over.scrollLeft = 200;
    wordAt = 350;
    await seek(figure);
    expect(over.scrollLeft).toBe(200);
    expect(picture.scrollLeft).toBe(200);
    point(figure, "pointerenter");
    point(figure, "pointermove");
    await pass(1_000);
    expect(live()).toHaveLength(0);
  });

  it("leave the rest of the page counted, and the block outlined, when a drawing cannot be painted", async () => {
    measured = true;
    const [figure] = await drawnOn();
    expect(imageIn(figure)).not.toBeNull();
    vi.stubGlobal(
      "Image",
      class {
        onerror = () => {};
        set src(_: string) {
          queueMicrotask(() => this.onerror());
        }
      },
    );
    const written = document.createElement("p");
    written.textContent = "a";
    document.body.prepend(written);
    const seeker = pageSeeker(document.body);
    expect(seeker.seek("a")).toEqual({ at: 1, of: 2 });
    await flush();
    expect(figure.dataset.sought).toBe("found");
    seeker.done(false);
    expect(figure.dataset.sought).toBeUndefined();
  });

  const held = () => {
    let found = () => {};
    finding = new Promise((done) => {
      found = done;
    });
    return async () => {
      found();
      await flush();
    };
  };

  it("never come back once the search closed while they were looked for", async () => {
    const [figure] = await drawnOn();
    const found = held();
    await seek(figure);
    expect(layerIn(figure)).toBeNull();
    blockMarked(figure, []);
    await found();
    expect(layerIn(figure)).toBeNull();
    expect(figure.dataset.sought).toBeUndefined();
  });

  it("never lie over a block taken back while they were looked for", async () => {
    const [figure] = await drawnOn();
    const found = held();
    await seek(figure);
    for (const one of lent) one.drop();
    await found();
    expect(layerIn(figure)).toBeNull();
    expect(figure.dataset.sought).toBeUndefined();
  });

  it("bring the word into view once they are there, when that was asked for before", async () => {
    const [figure] = await drawnOn();
    const block = vi.spyOn(figure, "scrollIntoView").mockImplementation(() => {});
    const found = held();
    await seek(figure);
    blockRevealed(figure);
    const all = vi.spyOn(Element.prototype, "scrollIntoView").mockImplementation(() => {});
    await found();
    expect(all).toHaveBeenCalledTimes(1);
    expect(block).not.toHaveBeenCalled();
  });

  it.each([
    ["still bring the word into view when they are asked for again meanwhile", SPOT, 1],
    ["bring nothing into view once the person is at a word elsewhere", undefined, 0],
  ])("%s", async (_, here, times) => {
    const [figure] = await drawnOn();
    const found = held();
    await seek(figure);
    blockRevealed(figure);
    blockMarked(figure, [SPOT], here);
    const all = vi.spyOn(Element.prototype, "scrollIntoView").mockImplementation(() => {});
    await found();
    expect(layerIn(figure)).not.toBeNull();
    expect(all).toHaveBeenCalledTimes(times);
  });

  it("bring the whole block into view when its word is found nowhere", async () => {
    markedBox = "0 0 99 99";
    const [figure] = await drawnOn();
    const block = vi.spyOn(figure, "scrollIntoView").mockImplementation(() => {});
    const found = held();
    await seek(figure);
    blockRevealed(figure);
    expect(block).not.toHaveBeenCalled();
    await found();
    expect(block).toHaveBeenCalledWith({ block: "center" });
    expect(figure.dataset.sought).toBe("here");
  });

  it("are only an outline on a block whose plugin draws no pictures", async () => {
    const [figure] = await drawnOn(["a"], null);
    await seek(figure);
    expect(layerIn(figure)).toBeNull();
    expect(figure.dataset.sought).toBe("here");
  });
});
