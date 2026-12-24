import { renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { BridgeRefusal, granted } from "../plugins/bridge";
import { mountPlugin, PLUGIN_ORIGIN, pluginAddress } from "../plugins/frame";
import { handless } from "../plugins/gesture";
import { answersKeys, KEYS_SAID } from "../plugins/keyed";
import { forgetLacking, useLacking } from "../plugins/lacking";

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
    const { frame } = mountPlugin(into, { id: "abc", page: "main" }, wiring());
    expect(frame.getAttribute("sandbox")).toBe("allow-scripts");
    expect(frame.src).toBe("http://tisty-plugin.localhost/abc/index.html");
    expect(frame.parentElement).toBe(into);
  });

  it("hears the page's search from a block's frame and from no other", () => {
    answersKeys(false);
    const asked = (["block", "view"] as const).map((page) => {
      const into = document.createElement("div");
      document.body.append(into);
      const { frame } = mountPlugin(into, { id: "abc", page }, wiring());
      const port = { postMessage: vi.fn(), close: vi.fn() };
      const event = new MessageEvent("message", { data: KEYS_SAID, origin: "null" });
      Object.defineProperties(event, {
        source: { value: frame.contentWindow },
        ports: { value: [port] },
      });
      window.dispatchEvent(event);
      return port.postMessage.mock.calls.flatMap(([told]) =>
        Array.isArray(told) ? told.map((one) => one.name) : [],
      );
    });
    expect(asked).toEqual([["seek"], []]);
  });

  it("names the frame for a screen reader and gives it no title to hover over", () => {
    const into = document.createElement("div");
    const { frame } = mountPlugin(into, { id: "abc", page: "main" }, wiring());
    expect(frame.getAttribute("aria-label")).toBe("abc");
    expect(frame.hasAttribute("title")).toBe(false);
  });

  it("uses the entry the plugin names", () => {
    const into = document.createElement("div");
    const { frame } = mountPlugin(
      into,
      { id: "abc", page: "view", entry: "ui/app.html" },
      wiring(),
    );
    expect(frame.src).toBe("http://tisty-plugin.localhost/abc/ui/app.html");
  });

  it("refuses to mount a plugin with a bad id", () => {
    const into = document.createElement("div");
    expect(() => mountPlugin(into, { id: "A", page: "main" }, wiring())).toThrow();
    expect(into.children).toHaveLength(0);
  });

  it("hands the plugin one port on the first load and nothing on a repeat", () => {
    const into = document.createElement("div");
    document.body.append(into);
    const { frame, bridge } = mountPlugin(into, { id: "abc", page: "main" }, wiring());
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
    expect(message).toEqual({
      tisty: 1,
      kind: "hello",
      api: "1.0",
      page: "main",
      permissions: [],
      look: expect.any(Object),
    });
    expect(target).toBe("*");
    expect(transfer).toHaveLength(1);
    expect(transfer[0]).toBeInstanceOf(MessagePort);
    expect(bridge.stopped).toBe(false);
  });

  it.each(["main", "view", "block", "block-window", "block-picture", "sheet"] as const)(
    "tells a %s page its kind and the permissions it was granted",
    (page) => {
      const into = document.createElement("div");
      document.body.append(into);
      const grants = granted(
        [{ permission: "tasks.read" }, { permission: "docs.read" }],
        [{ permission: "tasks.read" }],
      );
      const { frame } = mountPlugin(into, { id: "abc", page }, { methods: {}, grants });
      const post = vi
        .spyOn(frame.contentWindow as Window, "postMessage")
        .mockImplementation(() => {});
      frame.dispatchEvent(new Event("load"));
      expect(post.mock.calls[0]?.[0]).toMatchObject({
        api: "1.0",
        page,
        permissions: ["tasks.read"],
      });
    },
  );

  it("stops the bridge and removes the frame on a second load", () => {
    const into = document.createElement("div");
    document.body.append(into);
    const onStopped = vi.fn();
    const { frame, bridge } = mountPlugin(
      into,
      { id: "abc", page: "main" },
      { ...wiring(), onStopped },
    );
    vi.spyOn(frame.contentWindow as Window, "postMessage").mockImplementation(() => {});
    frame.dispatchEvent(new Event("load"));
    frame.dispatchEvent(new Event("load"));
    expect(bridge.stopped).toBe(true);
    expect(frame.isConnected).toBe(false);
    expect(onStopped).toHaveBeenCalledTimes(1);
  });

  it("removes the frame when the host stops it", () => {
    const into = document.createElement("div");
    const mounted = mountPlugin(into, { id: "abc", page: "main" }, wiring());
    mounted.stop();
    expect(mounted.frame.parentElement).toBeNull();
    expect(mounted.bridge.stopped).toBe(true);
  });
});

describe("what a refused call shows the person", () => {
  const offered = async (refusal: BridgeRefusal) => {
    forgetLacking();
    const into = document.createElement("div");
    document.body.append(into);
    const run = vi.fn(() => Promise.reject(refusal));
    const { frame } = mountPlugin(
      into,
      { id: "abc", page: "view" },
      {
        methods: { m: { permission: "docs.read", run } },
        grants: granted([{ permission: "docs.read" }], [{ permission: "docs.read" }]),
        acting: () => true,
      },
    );
    const post = vi
      .spyOn(frame.contentWindow as Window, "postMessage")
      .mockImplementation(() => {});
    frame.dispatchEvent(new Event("load"));
    const port = (post.mock.calls[0] as unknown as [unknown, string, MessagePort[]])[2][0];
    const heard = new Promise((done) => {
      port.onmessage = done;
    });
    port.postMessage(JSON.stringify({ jsonrpc: "2.0", id: 1, method: "m" }));
    await heard;
    const shown = renderHook(() => useLacking()).result.current;
    port.close();
    forgetLacking();
    return shown;
  };

  it("offers what can still be given", async () => {
    const lacks = { by: "person", permission: "docs.read", ask: "settings" };
    expect(await offered(new BridgeRefusal("denied", { data: { lacks } }))).toHaveLength(1);
  });

  it("offers nothing for a press that was missing", async () => {
    expect(await offered(handless())).toEqual([]);
  });
});
