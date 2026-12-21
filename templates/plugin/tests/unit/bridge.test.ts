import assert from "node:assert/strict";
import { beforeEach, test } from "node:test";

type Heard = (event: object) => void;
type Bridge = typeof import("../../src/bridge.ts");

const HELLO = {
  tisty: 1,
  kind: "hello",
  look: { theme: {}, hues: {}, urgent: "", lift: "", dark: false, language: "en" },
};
const top = { name: "Tisty" };
const page = { name: "a document" };
let heard: Heard;
let opened = 0;

const bridgeIn = async (parent: object): Promise<Bridge> => {
  const window = {
    top,
    parent,
    addEventListener: (_: string, hear: Heard) => {
      heard = hear;
    },
  };
  const documentElement = { style: { setProperty: () => {} } };
  Object.assign(globalThis, { window, document: { documentElement } });
  opened += 1;
  return import(`../../src/bridge.ts?${opened}`);
};

const greets = async (bridge: Bridge, source: object) => {
  const { port1, port2 } = new MessageChannel();
  heard({ data: HELLO, source, ports: [port2] });
  const met = await Promise.race([
    bridge.ready.then(() => true),
    new Promise((done) => setTimeout(done, 20, false)),
  ]);
  port1.close();
  return met;
};

beforeEach(() => {
  heard = () => {};
});

test("a view that hangs from Tisty's window hears its hello", async () => {
  assert.equal(await greets(await bridgeIn(top), top), true);
});

test("a block in a document hears the hello of Tisty's window, which is not its parent", async () => {
  assert.equal(await greets(await bridgeIn(page), top), true);
});

test("the page of a document cannot say hello in Tisty's place", async () => {
  const bridge = await bridgeIn(page);
  assert.equal(await greets(bridge, page), false);
  assert.equal(await greets(bridge, top), true);
});
