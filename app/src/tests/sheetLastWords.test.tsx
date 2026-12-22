import { act, cleanup, render } from "@testing-library/react";
import type { OpenPlugin } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Mounted } from "../api/pluginSheets";

const ipc = vi.hoisted(() => ({ call: vi.fn(), cancel: vi.fn() }));
const ports = vi.hoisted(() => [] as MessagePort[]);

vi.mock("../featureFlags", () => ({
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

import { asideWords, letAsideGo } from "../keptAside";
import { setOpen } from "../plugins/host";
import PluginSheet from "../plugins/PluginSheet";
import { settled } from "../saving";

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
  granted: ["ui.sheets.others", "docs.read", "docs.write"],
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
  await act(async () => void (await its.call("docs.read", { id: DOC })));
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
    if (name === "docs.read")
      return { id: DOC, print: disk.print, body: { text: disk.text, cut: false } };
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
    await act(async () => void (await its.call("docs.read", { id: DOC })));
    view.unmount();
    await ended();

    expect(disk.text).toBe("one, theirs");
    expect(asideWords(FILE)).toBe("one, mine");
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
