import { beforeEach, describe, expect, it, vi } from "vitest";
import { askedAhead } from "../plugins/ahead";
import type { Methods } from "../plugins/bridge";

const NETWORK = "links.getNetwork";
const near = { near: "task-1" };

type Asked = {
  args: unknown;
  signal?: AbortSignal;
  done: (value: unknown) => void;
  no: () => void;
};
let asked: Asked[];
let methods: Methods;

beforeEach(() => {
  asked = [];
  methods = {
    [NETWORK]: {
      permission: "links.read",
      longestAnswer: 7,
      run: (args, signal) =>
        new Promise((done, refuse) => {
          asked.push({ args, signal, done, no: () => refuse(new Error("failed")) });
        }),
    },
    "links.getCard": { permission: "links.read", run: async () => "a card" },
  };
});

describe("what a view is known to ask for first", () => {
  it("is asked before the view does, and its answer is the one the view gets", async () => {
    const ahead = askedAhead(methods, NETWORK, near);
    expect(asked.map((one) => one.args)).toEqual([near]);

    const got = ahead.methods[NETWORK].run({ ...near });
    asked[0].done("the network");

    await expect(got).resolves.toBe("the network");
    expect(asked).toHaveLength(1);
  });

  it("answers one call alone, so the next one reads it anew", async () => {
    const ahead = askedAhead(methods, NETWORK, near);
    asked[0].done("the network");
    await ahead.methods[NETWORK].run(near);

    const again = ahead.methods[NETWORK].run(near);
    asked[1].done("the network later");

    await expect(again).resolves.toBe("the network later");
  });

  it("goes on for the call that took it while another asks for the same", async () => {
    const ahead = askedAhead(methods, NETWORK, near);
    const first = ahead.methods[NETWORK].run(near);
    const second = ahead.methods[NETWORK].run(near);

    expect(asked[0].signal?.aborted).toBe(false);
    asked[0].done("first");
    asked[1].done("second");

    await expect(Promise.all([first, second])).resolves.toEqual(["first", "second"]);
  });

  it("is let go when the view asks for something else", async () => {
    const ahead = askedAhead(methods, NETWORK, near);

    const got = ahead.methods[NETWORK].run({});
    expect(asked[0].signal?.aborted).toBe(true);
    expect(asked[1].args).toEqual({});
    asked[1].done("another network");

    await expect(got).resolves.toBe("another network");
  });

  it("is asked again when it failed, and says so only if that fails too", async () => {
    const ahead = askedAhead(methods, NETWORK, near);
    asked[0].no();

    const got = ahead.methods[NETWORK].run(near);
    await vi.waitFor(() => expect(asked).toHaveLength(2));
    asked[1].no();

    await expect(got).rejects.toThrow("failed");
    expect(asked).toHaveLength(2);
  });

  it("stops with the call that took it, and is not asked again", async () => {
    const ahead = askedAhead(methods, NETWORK, near);
    const halt = new AbortController();
    const got = ahead.methods[NETWORK].run(near, halt.signal);

    halt.abort();
    expect(asked[0].signal?.aborted).toBe(true);
    asked[0].no();

    await expect(got).rejects.toThrow("failed");
    expect(asked).toHaveLength(1);
  });

  it("stops with a view that left before it asked", () => {
    const ahead = askedAhead(methods, NETWORK, near);

    ahead.stop();

    expect(asked[0].signal?.aborted).toBe(true);
  });

  it("keeps the permission and the limits of the call, and leaves the others as they are", () => {
    const ahead = askedAhead(methods, NETWORK, near);

    expect(ahead.methods[NETWORK]).toMatchObject({ permission: "links.read", longestAnswer: 7 });
    expect(ahead.methods["links.getCard"]).toBe(methods["links.getCard"]);
    expect(askedAhead(methods, "links.none", near).methods).toBe(methods);
  });
});
