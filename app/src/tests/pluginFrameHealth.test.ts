import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/events", () => ({ onTold: vi.fn(async () => () => undefined) }));
vi.mock("../api/plugins", () => ({
  pluginsHear: vi.fn(async () => undefined),
  pluginWorked: vi.fn(async () => undefined),
  pluginFailed: vi.fn(async () => "again"),
  pluginsOpen: vi.fn(async () => []),
}));

import type { OpenPlugin } from "../api/pluginOpened";
import { pluginFailed, pluginsHear } from "../api/plugins";
import type { Fault } from "../plugins/bridge";
import { mountPlugin, type PluginFrame } from "../plugins/frame";
import {
  FELL_WITHIN_MS,
  fell,
  PING_EVERY_MS,
  PING_METHOD,
  PING_WITHIN_MS,
  stopAll,
} from "../plugins/health";
import { setOpen } from "../plugins/host";
import { ACTED, KEYS_SAID, PRESSED, STEPPED, TURNED } from "../plugins/keyed";

const mounted: PluginFrame[] = [];
const told = vi.mocked(pluginFailed);

beforeEach(() => {
  told.mockReset();
  told.mockResolvedValue("again");
  vi.mocked(pluginsHear).mockClear();
});

afterEach(() => {
  for (const one of mounted.splice(0)) one.stop();
  vi.useRealTimers();
  document.body.replaceChildren();
});

function frameOf(
  id: string,
  extra: { hears?: string[]; mostPerSecond?: number; onStopped?: (fault?: Fault) => void } = {},
  on: Document = document,
) {
  const into = on.createElement("div");
  on.body.append(into);
  const { hears, mostPerSecond, onStopped } = extra;
  const one = mountPlugin(
    into,
    { id, page: "main", hears },
    { methods: {}, grants: new Map(), mostPerSecond, onStopped },
  );
  mounted.push(one);
  const handed = vi.spyOn(one.frame.contentWindow as Window, "postMessage");
  one.frame.dispatchEvent(new Event("load"));
  const port = (handed.mock.calls[0] as unknown as [unknown, string, MessagePort[]])[2][0];
  return { one, port };
}

describe("a frame's faults, told to Rust", () => {
  it("tells navigated when the frame loads another page, and takes it down", () => {
    const { one } = frameOf("kanban-board");

    one.frame.dispatchEvent(new Event("load"));

    expect(told).toHaveBeenCalledTimes(1);
    expect(told).toHaveBeenCalledWith("kanban-board", "navigated");
    expect(one.bridge.stopped).toBe(true);
    expect(one.frame.isConnected).toBe(false);
  });

  it("tells flooded when the frame sends more than the bridge takes in a second", async () => {
    const { one, port } = frameOf("kanban-board", { mostPerSecond: 3 });

    for (let n = 0; n < 10; n++) port.postMessage('{"jsonrpc":"2.0","id":999,"result":null}');

    await vi.waitFor(() => expect(one.bridge.stopped).toBe(true));
    expect(told).toHaveBeenCalledWith("kanban-board", "flooded");
    expect(told).toHaveBeenCalledTimes(1);
  });

  it("tells unreadable when the frame sends something that is not JSON text", async () => {
    const { one, port } = frameOf("kanban-board");

    port.postMessage("hello");

    await vi.waitFor(() => expect(one.bridge.stopped).toBe(true));
    expect(told).toHaveBeenCalledWith("kanban-board", "unreadable");
    expect(told).toHaveBeenCalledTimes(1);
  });

  it("tells that its process ended only for the page the engine names, while it is here", async () => {
    told.mockResolvedValue("stopped");
    const { one } = frameOf("kanban-board");
    const other = frameOf("calendar-view");
    const address = one.frame.src;

    await fell([address]);

    expect(told).toHaveBeenCalledExactlyOnceWith("kanban-board", "fallen");
    expect(one.frame.isConnected).toBe(false);
    expect(other.one.bridge.stopped).toBe(false);

    await fell([address]);
    expect(told).toHaveBeenCalledTimes(1);
  });

  it("tells nothing when the window lets the frame go", () => {
    const { one } = frameOf("kanban-board");

    one.stop();

    expect(told).not.toHaveBeenCalled();
  });

  it("takes every frame of the plugin down when Rust stops it for one frame's fault", async () => {
    told.mockResolvedValue("stopped");
    const hidden = frameOf("kanban-board");
    const view = frameOf("kanban-board");
    const other = frameOf("calendar-view");

    view.one.frame.dispatchEvent(new Event("load"));

    await vi.waitFor(() => expect(hidden.one.bridge.stopped).toBe(true));
    expect(other.one.bridge.stopped).toBe(false);
  });
});

describe("a ping still waiting for its answer", () => {
  async function pinged(id: string) {
    vi.useFakeTimers();
    const { one, port } = frameOf(id);
    const asked: string[] = [];
    port.onmessage = (event) => asked.push(String(event.data));
    port.postMessage('{"jsonrpc":"2.0","id":999,"result":null}');
    await vi.waitFor(() => expect(one.bridge.heard).toBe(true));
    await vi.advanceTimersByTimeAsync(PING_EVERY_MS);
    await vi.waitFor(() =>
      expect(asked.some((text) => text.includes(`"method":"${PING_METHOD}"`))).toBe(true),
    );
    return one;
  }

  it("counts as silence when nothing comes back", async () => {
    await pinged("kanban-board");

    await vi.advanceTimersByTimeAsync(PING_WITHIN_MS);

    expect(told).toHaveBeenCalledWith("kanban-board", "silent");
  });

  it("counts nothing once the plugin is let go", async () => {
    const one = await pinged("kanban-board");

    stopAll("kanban-board");
    await vi.advanceTimersByTimeAsync(PING_WITHIN_MS);

    expect(one.bridge.stopped).toBe(true);
    expect(told).not.toHaveBeenCalled();
  });
});

describe("a page inside the page of a document, when a process ends and the engine does not name it", () => {
  type Call = { id: number; method: string };

  const sheet = () => {
    const page = document.createElement("iframe");
    document.body.append(page);
    return page.contentDocument as Document;
  };

  async function talking(id: string, on: Document) {
    const { one, port } = frameOf(id, {}, on);
    const asked: Call[] = [];
    port.onmessage = (event) => asked.push(JSON.parse(String(event.data)));
    port.postMessage('{"jsonrpc":"2.0","id":999,"result":null}');
    await vi.waitFor(() => expect(one.bridge.heard).toBe(true));
    const pings = () => asked.filter(({ method }) => method === PING_METHOD);
    const answers = () => {
      for (const { id: call } of pings())
        port.postMessage(JSON.stringify({ jsonrpc: "2.0", id: call, result: null }));
    };
    return { one, pings, answers };
  }

  beforeEach(() => void vi.useFakeTimers());

  it("asks it at once, and tells that it ended when it says nothing", async () => {
    told.mockResolvedValue("stopped");
    const { one, pings } = await talking("kanban-board", sheet());

    const over = fell([]);
    await vi.waitFor(() => expect(pings()).toHaveLength(1));
    expect(told).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(PING_WITHIN_MS);
    await over;

    expect(told).toHaveBeenCalledExactlyOnceWith("kanban-board", "fallen");
    expect(one.bridge.stopped).toBe(true);
  });

  it("leaves a busy one that answers in time as it is, and asks it again the next time", async () => {
    const { one, pings, answers } = await talking("kanban-board", sheet());

    const over = fell([]);
    await vi.waitFor(() => expect(pings()).toHaveLength(1));
    await vi.advanceTimersByTimeAsync(PING_WITHIN_MS - 1_000);
    answers();
    await over;

    expect(told).not.toHaveBeenCalled();
    expect(one.bridge.stopped).toBe(false);
    expect(one.frame.isConnected).toBe(true);

    const next = fell([]);
    await vi.waitFor(() => expect(pings()).toHaveLength(2));
    answers();
    await next;
    expect(told).not.toHaveBeenCalled();
  });

  it("counts once for two pages of a plugin and for two notices of the same end", async () => {
    const on = sheet();
    await talking("kanban-board", on);
    await talking("kanban-board", on);

    const over = Promise.all([fell([]), fell([])]);
    await vi.advanceTimersByTimeAsync(PING_WITHIN_MS);
    await over;

    expect(told).toHaveBeenCalledExactlyOnceWith("kanban-board", "fallen");
  });

  it("asks one that wrote another path as its own, and leaves it when it answers", async () => {
    told.mockResolvedValue("stopped");
    const { one, pings, answers } = await talking("kanban-board", document);
    const written = one.frame.src.replace("index.html", "a/page/of/its/own");

    const alive = fell([written]);
    await vi.waitFor(() => expect(pings()).toHaveLength(1));
    answers();
    await alive;
    expect(told).not.toHaveBeenCalled();
    expect(one.bridge.stopped).toBe(false);

    const over = fell([written]);
    await vi.advanceTimersByTimeAsync(FELL_WITHIN_MS);
    await over;
    expect(told).toHaveBeenCalledExactlyOnceWith("kanban-board", "fallen");
  });

  it("asks nothing of a page of the window itself, which the engine names", async () => {
    const { one, pings } = await talking("kanban-board", document);

    await fell([]);
    await vi.advanceTimersByTimeAsync(PING_WITHIN_MS);

    expect(pings()).toEqual([]);
    expect(told).not.toHaveBeenCalled();
    expect(one.bridge.stopped).toBe(false);
  });
});

describe("a frame joining the hall", () => {
  it("asks the core for the kinds its plugin was let hear and for nothing more", async () => {
    frameOf("kanban-board", { hears: ["tasks", "calendar"] });

    await vi.waitFor(() => expect(pluginsHear).toHaveBeenLastCalledWith(["tasks"]));
  });

  it("does not join for a plugin that hears nothing", async () => {
    frameOf("quiet-plugin", { hears: [] });
    frameOf("odd-plugin", { hears: ["calendar"] });
    frameOf("plain-plugin");

    await new Promise((resolve) => setTimeout(resolve, 30));

    expect(vi.mocked(pluginsHear).mock.calls.flat(2)).toEqual([]);
  });

  it("leaves the hall when the frame is let go", async () => {
    const { one } = frameOf("kanban-board", { hears: ["docs"] });
    await vi.waitFor(() => expect(pluginsHear).toHaveBeenLastCalledWith(["docs"]));

    one.stop();

    await vi.waitFor(() => expect(pluginsHear).toHaveBeenLastCalledWith([]));
  });
});

describe("a frame that takes the keys the person did not give it", () => {
  const writing = () => {
    const field = document.createElement("input");
    document.body.append(field);
    field.focus();
    return field;
  };
  const keyed = (frame: HTMLIFrameElement) => {
    const port = {
      postMessage: vi.fn(),
      close: vi.fn(),
      onmessage: null as ((said: { data: unknown }) => void) | null,
    };
    const event = new MessageEvent("message", { data: KEYS_SAID, origin: "null" });
    Object.defineProperties(event, {
      source: { value: frame.contentWindow },
      ports: { value: [port] },
    });
    window.dispatchEvent(event);
    return (data: string) => port.onmessage?.({ data });
  };
  const takes = async (frame: HTMLIFrameElement, say: (data: string) => void) => {
    frame.focus();
    say(TURNED);
    await vi.advanceTimersByTimeAsync(100);
  };

  let later = 0;
  beforeEach(() => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "performance"] });
    vi.spyOn(document, "hasFocus").mockReturnValue(true);
    vi.spyOn(HTMLIFrameElement.prototype, "contentDocument", "get").mockReturnValue(null);
    later += 60_000;
    vi.advanceTimersByTime(later);
  });
  afterEach(() => {
    vi.restoreAllMocks();
    vi.useRealTimers();
  });

  it("is stopped for insisting, counted as flooding, and whoever shows it is told why", async () => {
    const onStopped = vi.fn();
    const { one } = frameOf("kanban-board", { onStopped });
    const say = keyed(one.frame);
    const field = writing();

    await takes(one.frame, say);
    await takes(one.frame, say);
    await takes(one.frame, say);
    expect(document.activeElement).toBe(field);
    expect(one.bridge.stopped).toBe(false);
    await takes(one.frame, say);

    expect(one.bridge.stopped).toBe(true);
    expect(told).toHaveBeenCalledExactlyOnceWith("kanban-board", "flooded");
    expect(onStopped).toHaveBeenCalledExactlyOnceWith("flooded");
  });

  const tistys = {
    id: "kanban-board",
    name: "Kanban",
    granted: [],
    provenance: "reviewedToChangeTisty",
    together: true,
  } as unknown as OpenPlugin;

  it.each([
    ["one of Tisty's own in the open list keeps them", [tistys], undefined, true],
    ["one of Tisty's own told by whoever mounts it keeps them", [], tistys, true],
    [
      "a community one in the open list does not",
      [{ ...tistys, together: false }],
      undefined,
      false,
    ],
  ])("is watched by who it is: %s", async (_who, open, from, keeps) => {
    setOpen(open as OpenPlugin[]);
    const into = document.createElement("div");
    document.body.append(into);
    const one = mountPlugin(
      into,
      { id: "kanban-board", page: "main", ...(from ? { from } : {}) },
      { methods: {}, grants: new Map() },
    );
    mounted.push(one);
    const say = keyed(one.frame);
    const field = writing();

    await takes(one.frame, say);
    setOpen(null);

    expect(document.activeElement).toBe(keeps ? one.frame : field);
  });

  it("keeps them when its page says the person walked there with Tab", async () => {
    const { one } = frameOf("kanban-board");
    const say = keyed(one.frame);
    writing();

    say(STEPPED);
    await takes(one.frame, say);

    expect(document.activeElement).toBe(one.frame);
  });

  it.each([
    ["pressed inside it", PRESSED],
    ["only acted", ACTED],
  ])("is judged by what its page says, when the person %s", async (_what, word) => {
    const { one } = frameOf("kanban-board");
    const say = keyed(one.frame);
    const field = writing();
    vi.advanceTimersByTime(10);

    say(word);
    await takes(one.frame, say);

    expect(document.activeElement).toBe(word === PRESSED ? one.frame : field);
  });
});
