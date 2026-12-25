import { afterEach, describe, expect, it, vi } from "vitest";
import rules from "../../../create-tisty-plugin/template/sdk/rules.json";
import * as template from "../../../create-tisty-plugin/template/sdk/simulated.mjs";
import { BridgeRefusal, type Methods, openBridge } from "../plugins/bridge";
import { mountPlugin, pluginAddress } from "../plugins/frame";

// What it is made of is no part of what its types offer to who writes a plugin.
interface Inner {
  answering(how: object): (entry: string, method: unknown, args?: unknown) => Promise<object>;
  held(how: { address: string; hello: object; inDocument: boolean }): void;
  helloIn(language: string): object;
  wired(said: object): object;
}
const { answering, held, helloIn, wired } = template as unknown as Inner;
const { refuses } = template;

const METHODS: Record<string, readonly string[]> = rules.methods;
const GRANTED = ["tasks.read", "store.own"];
const CARDS = { items: [{ id: "1" }], next: null };

const real = async (method: unknown, args?: unknown) => {
  const { port1, port2 } = new MessageChannel();
  const run: Record<string, () => Promise<unknown>> = {
    "tasks.list": async () => CARDS,
    "tasks.get": async () => {
      throw new BridgeRefusal("missing");
    },
    "store.get": async () => {
      throw new Error("broken");
    },
    "store.set": async () => undefined,
  };
  const methods: Methods = Object.fromEntries(
    Object.entries(METHODS).map(([name, [permission]]) => [
      name,
      { permission, run: run[name] ?? (async () => null) },
    ]),
  );
  const grants = new Map(GRANTED.map((permission) => [permission, { permission }]));
  const bridge = openBridge(port1, { methods, grants });
  const reply = new Promise((done) => {
    port2.onmessage = ({ data }) => done(JSON.parse(data));
  });
  port2.postMessage(JSON.stringify({ jsonrpc: "2.0", id: 7, method, params: args }));
  const said = await reply;
  bridge.stop();
  port2.close();
  return said;
};

const simulated = async (method: unknown, args?: unknown) => {
  const answers = {
    "tasks.list": CARDS,
    "tasks.get": refuses("missing"),
    "store.get": () => {
      throw new Error("broken");
    },
    "store.set": () => undefined,
  };
  const told = { methods: METHODS, permissions: [], contributes: { blocks: [] } };
  const answer = answering({ told, granted: new Set(GRANTED), answers });
  return { jsonrpc: "2.0", id: 7, ...wired(await answer("view.html", method, args)) };
};

const mounted = (mount: (into: HTMLElement) => HTMLIFrameElement) => {
  const into = document.createElement("div");
  document.body.append(into);
  const frame = mount(into);
  const post = vi.spyOn(frame.contentWindow as Window, "postMessage").mockImplementation(() => {});
  frame.dispatchEvent(new Event("load"));
  const [hello, target, ports] = post.mock.calls[0] as unknown as [object, string, unknown[]];
  const attributes = Object.fromEntries(
    [...frame.attributes]
      .filter(({ name }) => !["src", "aria-label"].includes(name))
      .map(({ name, value }) => [name, value]),
  );
  return { attributes, hello, target, ports: ports.length };
};

const shape = (value: unknown): unknown =>
  typeof value === "object" && value !== null
    ? Object.fromEntries(
        Object.entries(value)
          .sort(([one], [other]) => (one < other ? -1 : 1))
          .map(([name, one]) => [name, shape(one)]),
      )
    : typeof value;

afterEach(() => {
  document.body.replaceChildren();
  vi.restoreAllMocks();
});

describe("the simulated Tisty of the plugin template", () => {
  it.each([
    ["a call that is answered", "tasks.list", {}],
    ["a call with nothing said", "tasks.list", undefined],
    ["an answer of nothing", "store.set", {}],
    ["a refusal with its reason", "tasks.get", {}],
    ["a call that breaks", "store.get", {}],
    ["a call without its permission", "tasks.create", {}],
    ["a call Tisty does not have", "tasks.burn", {}],
    ["a name every object has", "constructor", {}],
    ["a list in place of its arguments", "tasks.list", []],
    ["a list in place of its arguments, without its permission", "tasks.create", []],
    ["a list in place of its arguments, for a call Tisty does not have", "tasks.burn", []],
    ["null in place of its arguments", "tasks.list", null],
  ])("answers %s as the bridge does", async (_, method, args) => {
    const told = (reply: unknown) => {
      const { error, ...rest } = reply as { error?: { data: { said: unknown } } };
      return error
        ? { ...rest, error: { ...error, data: { ...error.data, said: typeof error.data.said } } }
        : rest;
    };
    expect(told(await simulated(method, args))).toEqual(told(await real(method, args)));
  });

  it("holds a frame and greets it as the window does", () => {
    const window = mounted(
      (into) =>
        mountPlugin(into, { id: "open-tasks", page: "view" }, { methods: {}, grants: new Map() })
          .frame,
    );
    document.body.replaceChildren();
    const pretend = mounted(() => {
      held({
        address: pluginAddress("open-tasks"),
        hello: helloIn("en"),
        inDocument: false,
      });
      return document.body.querySelector("iframe") as HTMLIFrameElement;
    });
    expect(pretend.attributes).toEqual(window.attributes);
    expect(pretend.target).toBe(window.target);
    expect(pretend.ports).toBe(window.ports);
    expect(shape(pretend.hello)).toEqual(shape(window.hello));
    expect({ ...pretend.hello, look: null }).toEqual({ ...window.hello, look: null });
  });
});
