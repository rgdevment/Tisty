import { act, cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import type { Mounted } from "../api/pluginSheets";

const ipc = vi.hoisted(() => ({ call: vi.fn(), cancel: vi.fn() }));
const ports = vi.hoisted(() => [] as MessagePort[]);

vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  PICK_UP_AND_RELAY: false,
  PHONE_JOINING: false,
  PLUGINS: true,
}));
vi.mock("../api/plugins", () => ({
  callToken: () => "token",
  pluginCall: ipc.call,
  pluginCancel: ipc.cancel,
}));
vi.mock("../plugins/frame", async (original) => {
  const real = await original<typeof import("../plugins/frame")>();
  const { openBridge } = await import("../plugins/bridge");
  return {
    ...real,
    mountPlugin: (into: HTMLElement, _plugin: unknown, wiring: never) => {
      const frame = document.createElement("iframe");
      into.append(frame);
      const { port1, port2 } = new MessageChannel();
      const bridge = openBridge(port1, wiring);
      ports.push(port2);
      return {
        frame,
        bridge,
        loaded: true,
        stop: () => {
          bridge.stop();
          frame.remove();
        },
      };
    },
  };
});

import { asideWords, letAsideGo, setAside } from "../keptAside";
import { setOpen } from "../plugins/host";
import { setOpener } from "../plugins/opening";
import PluginSheet from "../plugins/PluginSheet";
import { queued, settled } from "../saving";

const FILE = "ideas.md";
const DOC = "doc-1";
const disk = { text: "", print: "" };
const says = (text: string) => {
  disk.text = text;
  disk.print = `print of ${text}`;
};

const owner: OpenPlugin = {
  id: "ideas",
  name: "Ideas",
  hears: [],
  contributes: { commands: [], views: [], bars: [], blocks: [], sheets: [] },
  granted: ["ui.sheets-others", "docs.read", "docs.write", "ui.open"],
} as unknown as OpenPlugin;

const mounted = {
  plugin: "ideas",
  kind: "ideas",
  entry: "sheet.html",
  layout: "own",
  sheet: { doc: DOC, title: "Ideas", book: "", today: "2026-12-22", writable: true },
} as unknown as Mounted;

// The page as the plugin's own thread: what it does lands after what the window is doing now.
const page = () => {
  const port = ports[ports.length - 1];
  let asked = 0;
  const answers = new Map<number, (said: unknown) => void>();
  let lateKeys: (() => void) | undefined;
  const send = (message: object) =>
    port.postMessage(JSON.stringify({ jsonrpc: "2.0", ...message }));
  port.onmessage = ({ data }) => {
    const said = JSON.parse(data);
    if ("method" in said) {
      lateKeys?.();
      lateKeys = undefined;
      return send({ id: said.id, result: null });
    }
    answers.get(said.id)?.(said.result);
  };
  const call = (method: string, params: object) => {
    asked += 1;
    const id = asked;
    send({ id, method, params });
    return new Promise<unknown>((done) => answers.set(id, done));
  };
  return {
    call,
    // Keys the page has not got to when the window lets it go: it takes them before it answers anything.
    behind: (keys: () => void) => {
      lateKeys = keys;
    },
  };
};

const opened = async () => {
  const view = render(
    <PluginSheet file={FILE} mounted={mounted} body={disk.text} onFailed={() => {}} />,
  );
  const its = page();
  await act(async () => void (await its.call("docs.get", { id: DOC })));
  return { view, its };
};
const ended = () =>
  act(async () => {
    await new Promise((done) => setTimeout(done, 50));
    await settled();
  });

beforeEach(() => {
  ports.length = 0;
  says("one");
  letAsideGo(FILE);
  ipc.cancel.mockReset().mockResolvedValue(undefined);
  ipc.call.mockReset().mockImplementation(async (_id: string, name: string, args: never) => {
    const asked = args as { print?: string; text: string };
    if (name === "docs.get")
      return { id: DOC, print: disk.print, body: { text: disk.text, cut: false } };
    if (name === "docs.append") {
      await new Promise((done) => setTimeout(done, 20));
      says(disk.text + asked.text);
      return { id: DOC, print: disk.print };
    }
    if (asked.print !== disk.print) throw "changed";
    says(asked.text);
    return { id: DOC, print: disk.print };
  });
  setOpen([owner]);
});
afterEach(() => {
  cleanup();
  setOpen(null);
});

describe("the last words of a page the person leaves at once", () => {
  it("are kept when they were already on their way", async () => {
    const { view, its } = await opened();
    await act(async () => void (await its.call("sheet.hold", { text: "zeta" })));

    void its.call("sheet.hold", { text: "zetados" });
    view.unmount();
    await ended();

    expect(disk.text).toBe("zetados");
  });

  it("are kept when the page had not got to those keys yet", async () => {
    const { view, its } = await opened();
    await act(async () => void (await its.call("sheet.hold", { text: "zeta" })));

    its.behind(() => void its.call("sheet.hold", { text: "zetados" }));
    view.unmount();
    await ended();

    expect(disk.text).toBe("zetados");
  });

  it("never take the place of what someone else wrote meanwhile", async () => {
    const { view, its } = await opened();
    await act(async () => void (await its.call("sheet.hold", { text: "one, mine" })));
    says("one, theirs");

    // It reads theirs, and is let go before it says its own words over them.
    await act(async () => void (await its.call("docs.get", { id: DOC })));
    view.unmount();
    await ended();

    expect(disk.text).toBe("one, theirs");
    expect(asideWords(FILE)).toBe("one, mine");
  });

  describe("of a page that never answers", () => {
    const passed = async (ms: number) => {
      await act(() => vi.advanceTimersByTimeAsync(ms));
      for (let turns = 0; turns < 5; turns += 1)
        await act(() => new Promise<void>((done) => setImmediate(done)));
    };
    const silent = () => {
      ports[ports.length - 1].onmessage = null;
    };
    beforeEach(() => {
      vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
      (Element.prototype as { moveBefore?: unknown }).moveBefore = function (
        this: Element,
        one: Node,
      ) {
        this.append(one);
      };
    });
    afterEach(() => {
      vi.useRealTimers();
      delete (Element.prototype as { moveBefore?: unknown }).moveBefore;
    });

    it("are kept as far as they were heard, and its frame is let go in two seconds", async () => {
      const { view, its } = await opened();
      await act(async () => void (await its.call("sheet.hold", { text: "zeta" })));
      silent();
      view.unmount();

      await passed(1_900);
      expect(document.querySelectorAll("iframe")).toHaveLength(1);
      await passed(200);

      expect(document.querySelectorAll("iframe")).toHaveLength(0);
      expect(disk.text).toBe("zeta");
    });

    it("cannot take the keys from where the person went", async () => {
      const { view } = await opened();
      silent();
      const field = document.createElement("input");
      document.body.append(field);
      view.unmount();
      field.focus();

      const leaving = document.querySelector("iframe");
      leaving?.setAttribute("tabindex", "0");
      leaving?.focus();
      window.dispatchEvent(new Event("blur"));

      expect(leaving).not.toBeNull();
      expect(document.activeElement).toBe(field);
      field.remove();
      await passed(2_100);
    });

    const leftWriting = async () => {
      const { view, its } = await opened();
      await act(async () => void (await its.call("sheet.hold", { text: "zeta" })));
      const write = { lands: () => {}, fails: (_why: string) => {} };
      ipc.call.mockImplementationOnce(
        () =>
          new Promise((done, refuse) => {
            write.lands = () => done({ id: DOC, print: "print of zeta" });
            write.fails = refuse;
          }),
      );
      void its.call("docs.update", { id: DOC, print: disk.print, text: "zeta" });
      await passed(0);
      silent();
      view.unmount();

      await passed(2_100);
      await passed(10_100);
      expect(document.querySelectorAll("iframe")).toHaveLength(0);
      expect(asideWords(FILE)).not.toBe("zeta");
      await passed(18_100);
      expect(asideWords(FILE)).toBe("zeta");
      return write;
    };

    it("lets its frame go though a write of its own never ends, and sets the words aside", async () => {
      const write = await leftWriting();

      write.lands();
      await passed(0);
      expect(asideWords(FILE)).toBeUndefined();
    });

    it("gives back what was set aside before, once its own words land", async () => {
      setAside(FILE, "from another day");
      const write = await leftWriting();

      write.lands();
      await passed(0);
      expect(asideWords(FILE)).toBe("from another day");
    });

    it("keeps the words aside when the write is refused at last and theirs cannot land either", async () => {
      const write = await leftWriting();
      ipc.call.mockRejectedValue("changed");
      write.fails("changed");
      await passed(0);

      expect(asideWords(FILE)).toBe("zeta");
    });
  });

  it("are all there for whoever opens the document next, though some still wait their turn", async () => {
    const { view, its } = await opened();
    for (const text of [", two", ", three", ", four"])
      void its.call("docs.append", { id: DOC, text });
    await act(() => new Promise<void>((done) => setTimeout(done, 5)));

    view.unmount();
    const next = await act(() => queued(FILE, async () => disk.text));

    expect(next).toBe("one, two, three, four");
  });

  it("leave with the entry moved, which the page could open though it cannot read it", async () => {
    const opens = vi.fn();
    setOpener(({ id }) => ({ read: ["tasks.get", id], open: () => opens(id) }));
    const { view, its } = await opened();
    ipc.call.mockImplementation(async (_id: string, name: string) => {
      if (name !== "docs.moveEntry") throw "denied";
      await new Promise((done) => setTimeout(done, 20));
      says(`${disk.text}, less an entry`);
      return { id: "made", removed: true, title: "Buy milk" };
    });
    const move = () => its.call("docs.moveEntry", { doc: DOC, kind: "task" });

    await act(async () => void (await its.call("ui.open", { kind: "task", id: "made" })));
    expect(opens).not.toHaveBeenCalled();
    await act(async () => void (await move()));
    await act(async () => void (await its.call("ui.open", { kind: "task", id: "made" })));
    expect(opens).toHaveBeenCalledWith("made");

    void move();
    void move();
    await act(() => new Promise<void>((done) => setTimeout(done, 5)));
    view.unmount();
    const next = await act(() => queued(FILE, async () => disk.text));
    expect(next).toBe("one, less an entry, less an entry, less an entry");
    setOpener(null);
  });

  it("does not take back an entry already sent", async () => {
    const { view, its } = await opened();
    let kept = (_said: unknown) => {};
    ipc.call.mockImplementationOnce(
      () =>
        new Promise((done) => {
          kept = done;
        }),
    );
    void its.call("docs.addEntry", { doc: DOC, text: "an entry" });
    await act(() => new Promise<void>((done) => setTimeout(done, 20)));

    view.unmount();
    await act(() => new Promise<void>((done) => setTimeout(done, 20)));

    expect(ipc.cancel).not.toHaveBeenCalled();
    kept({ id: DOC, print: "after" });
    await ended();
    expect(ipc.cancel).not.toHaveBeenCalled();
  });
});
