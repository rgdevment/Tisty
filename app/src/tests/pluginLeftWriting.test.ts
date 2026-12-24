import { beforeEach, describe, expect, it, vi } from "vitest";

const ipc = vi.hoisted(() => ({ call: vi.fn(), cancel: vi.fn() }));
vi.mock("../api/plugins", () => ({
  callToken: () => "token",
  pluginCall: ipc.call,
  pluginCancel: ipc.cancel,
}));

import { openBridge } from "../plugins/bridge";
import { reads } from "../plugins/methods";

const GRANTED = ["tasks.read", "docs.write", "tasks.write", "store.own"];

let plugin = "";
let many = 0;

const asked = async (method: string, timeoutMs?: number) => {
  const { port1, port2 } = new MessageChannel();
  const bridge = openBridge(port1, {
    methods: reads(plugin),
    grants: new Map(GRANTED.map((permission) => [permission, { permission }])),
    timeoutMs,
  });
  port2.postMessage(JSON.stringify({ jsonrpc: "2.0", id: 1, method, params: {} }));
  await vi.waitFor(() => expect(ipc.call).toHaveBeenCalled());
  return { bridge, port: port2 };
};

beforeEach(() => {
  many += 1;
  plugin = `acme-${many}`;
  ipc.cancel.mockReset().mockResolvedValue(undefined);
  ipc.call.mockReset().mockImplementation(() => new Promise(() => {}));
});

describe("what a plugin was writing when the person left its page", () => {
  it.each(["docs.addEntry", "docs.update", "tasks.create", "store.set"])(
    "goes on to the end: %s",
    async (method) => {
      const { bridge } = await asked(method);

      bridge.stop();

      expect(ipc.cancel).not.toHaveBeenCalled();
    },
  );

  it("goes on when Tisty stops the page for taking the keys", async () => {
    const { bridge } = await asked("docs.addEntry");

    bridge.stop("flooded");

    expect(ipc.cancel).not.toHaveBeenCalled();
  });

  it("stops when it only read", async () => {
    const { bridge } = await asked("tasks.list");

    bridge.stop();

    expect(ipc.cancel).toHaveBeenCalledWith(plugin, "token");
  });

  it("goes on though it takes long, and only a read is given up", async () => {
    await asked("docs.addEntry", 20);
    await new Promise((done) => setTimeout(done, 100));
    expect(ipc.cancel).not.toHaveBeenCalled();

    await asked("tasks.list", 20);
    await vi.waitFor(() => expect(ipc.cancel).toHaveBeenCalledWith(plugin, "token"));
  });

  it("stops when the plugin broke the bridge", async () => {
    const { port } = await asked("docs.addEntry");

    port.postMessage("no JSON at all");

    await vi.waitFor(() => expect(ipc.cancel).toHaveBeenCalledWith(plugin, "token"));
  });
});
