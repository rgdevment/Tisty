import { afterEach, describe, expect, it, vi } from "vitest";
import type { Method } from "../plugins/bridge";
import { mountPlugin, PLUGIN_ORIGIN, pluginAddress } from "../plugins/frame";

const wiring = () => ({ methods: {}, grants: new Map() });

afterEach(() => {
  document.body.replaceChildren();
});

describe("pluginAddress", () => {
  it("builds the index address by default", () => {
    expect(pluginAddress("my-plugin")).toBe("http://tisty-plugin.localhost/my-plugin/index.html");
    expect(PLUGIN_ORIGIN).toBe("http://tisty-plugin.localhost");
  });

  it("builds it as the Mac's engine serves the scheme when the window runs there", async () => {
    vi.resetModules();
    const told = vi
      .spyOn(navigator, "userAgent", "get")
      .mockReturnValue("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)");
    try {
      const onMac = await import("../plugins/frame");
      expect(onMac.pluginAddress("my-plugin")).toBe(
        "tisty-plugin://localhost/my-plugin/index.html",
      );
    } finally {
      told.mockRestore();
      vi.resetModules();
    }
  });

  it("builds the address of a file in a folder", () => {
    expect(pluginAddress("abc", "ui/main.js")).toBe("http://tisty-plugin.localhost/abc/ui/main.js");
  });

  it("refuses an id that is not well formed", () => {
    for (const id of ["ab", "A-b", "a-", "a--b", "1ab", "a".repeat(41), "", "a/b", "a%2fb"]) {
      expect(() => pluginAddress(id), id).toThrow();
    }
  });

  it("refuses a path that could leave the package", () => {
    for (const entry of [
      "..",
      "../x",
      "a/../b",
      ".x",
      "a/.x",
      "a//b",
      "",
      "a\\b",
      "a%2e",
      "%2e%2e",
      "é.js",
      "a b",
    ]) {
      expect(() => pluginAddress("abc", entry), entry).toThrow();
    }
  });
});

describe("mountPlugin", () => {
  it("makes a sandboxed frame at the plugin address inside the host", () => {
    const into = document.createElement("div");
    document.body.append(into);
    const { frame } = mountPlugin(into, { id: "abc" }, wiring());
    expect(frame.getAttribute("sandbox")).toBe("allow-scripts");
    expect(frame.src).toBe("http://tisty-plugin.localhost/abc/index.html");
    expect(frame.parentElement).toBe(into);
  });

  it("uses the entry the plugin names", () => {
    const into = document.createElement("div");
    const { frame } = mountPlugin(into, { id: "abc", entry: "ui/app.html" }, wiring());
    expect(frame.src).toBe("http://tisty-plugin.localhost/abc/ui/app.html");
  });

  it("refuses to mount a plugin with a bad id", () => {
    const into = document.createElement("div");
    expect(() => mountPlugin(into, { id: "A" }, wiring())).toThrow();
    expect(into.children).toHaveLength(0);
  });

  it("hands the plugin one port on the first load and nothing on a repeat", () => {
    const into = document.createElement("div");
    document.body.append(into);
    const { frame, bridge } = mountPlugin(into, { id: "abc" }, wiring());
    const post = vi
      .spyOn(frame.contentWindow as Window, "postMessage")
      .mockImplementation(() => {});
    frame.dispatchEvent(new Event("load"));
    expect(post).toHaveBeenCalledTimes(1);
    const [message, target, transfer] = post.mock.calls[0] as unknown as [
      unknown,
      string,
      unknown[],
    ];
    expect(message).toEqual({ tisty: 1, kind: "hello", look: expect.any(Object) });
    expect(target).toBe("*");
    expect(transfer).toHaveLength(1);
    expect(transfer[0]).toBeInstanceOf(MessagePort);
    expect(bridge.stopped).toBe(false);
  });

  it("answers a method its maker added once the frame was there, as the height of a block or a sheet", async () => {
    const into = document.createElement("div");
    document.body.append(into);
    const methods: Record<string, Method> = {};
    const grants = new Map([["ui.blocks", { permission: "ui.blocks" }]]);
    const { frame } = mountPlugin(into, { id: "abc" }, { methods, grants });
    methods["block.size"] = {
      permission: "ui.blocks",
      run: async (args) => {
        frame.style.height = `${(args as { height: number }).height}px`;
        return null;
      },
    };
    const post = vi
      .spyOn(frame.contentWindow as Window, "postMessage")
      .mockImplementation(() => {});
    frame.dispatchEvent(new Event("load"));
    const [port] = (post.mock.calls[0] as unknown as [unknown, string, MessagePort[]])[2];
    const heard = new Promise((done) => {
      port.onmessage = ({ data }) => done(data);
    });

    port.postMessage({ kind: "call", id: 1, method: "block.size", args: '{"height":168}' });

    expect(await heard).toMatchObject({ kind: "reply", id: 1, ok: true });
    expect(frame.style.height).toBe("168px");
  });

  it("stops the bridge and removes the frame on a second load", () => {
    const into = document.createElement("div");
    document.body.append(into);
    const onStopped = vi.fn();
    const { frame, bridge } = mountPlugin(into, { id: "abc" }, { ...wiring(), onStopped });
    vi.spyOn(frame.contentWindow as Window, "postMessage").mockImplementation(() => {});
    frame.dispatchEvent(new Event("load"));
    frame.dispatchEvent(new Event("load"));
    expect(bridge.stopped).toBe(true);
    expect(frame.isConnected).toBe(false);
    expect(onStopped).toHaveBeenCalledTimes(1);
  });

  it("removes the frame when the host stops it", () => {
    const into = document.createElement("div");
    const mounted = mountPlugin(into, { id: "abc" }, wiring());
    mounted.stop();
    expect(mounted.frame.parentElement).toBeNull();
    expect(mounted.bridge.stopped).toBe(true);
  });
});
