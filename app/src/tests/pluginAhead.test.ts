import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { allAhead, askedAhead } from "../plugins/ahead";
import { BridgeRefusal, type Methods } from "../plugins/bridge";

const NETWORK = "links.getNetwork";
const near = { near: "task-1" };

type Asked = {
  args: unknown;
  signal?: AbortSignal;
  done: (value: unknown) => void;
  no: (error?: unknown) => void;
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
          const no = (error: unknown = new Error("failed")) => refuse(error);
          asked.push({ args, signal, done, no });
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

  it.each(["denied", "missing", "invalid", "locked"] as const)(
    "hands on a %s as it came, to whoever asks, with no second call",
    async (code) => {
      const refusal = new BridgeRefusal(code, { data: { id: "task-1" } as never });
      const ahead = askedAhead(methods, NETWORK, near);
      asked[0].no(refusal);

      await expect(ahead.methods[NETWORK].run(near)).rejects.toBe(refusal);
      expect(asked).toHaveLength(1);
    },
  );

  it.each(["busy", "failed", "stopped", "timeout"] as const)(
    "is asked again after a %s",
    async (code) => {
      const ahead = askedAhead(methods, NETWORK, near);
      asked[0].no(new BridgeRefusal(code));

      const got = ahead.methods[NETWORK].run(near);
      await vi.waitFor(() => expect(asked).toHaveLength(2));
      asked[1].done("the network");

      await expect(got).resolves.toBe("the network");
    },
  );

  it("is asked again when it was let go once taken, whatever the cut reading says", async () => {
    const ahead = askedAhead(methods, NETWORK, near);
    const got = ahead.methods[NETWORK].run(near);

    ahead.stop();
    asked[0].no(new BridgeRefusal("denied"));
    await vi.waitFor(() => expect(asked).toHaveLength(2));
    asked[1].done("the network");

    await expect(got).resolves.toBe("the network");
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

describe("several things a card is known to ask for", () => {
  const CARD = "links.getCard";
  const both = { [NETWORK]: near, [CARD]: { id: "doc-1" } };

  beforeEach(() => {
    vi.useFakeTimers();
    methods = { ...methods, [CARD]: methods[NETWORK] };
  });
  afterEach(() => void vi.useRealTimers());

  it("are all asked at once, and each answer goes to the first call for the same, once", async () => {
    const ahead = allAhead(methods, both, 1_000);
    expect(asked.map((one) => one.args)).toEqual([near, { id: "doc-1" }]);
    asked[0].done("the network");
    asked[1].done("the card");

    await expect(ahead.methods[CARD].run({ id: "doc-1" })).resolves.toBe("the card");
    await expect(ahead.methods[NETWORK].run({ ...near })).resolves.toBe("the network");
    expect(asked).toHaveLength(2);

    const again = ahead.methods[NETWORK].run(near);
    expect(asked).toHaveLength(3);
    asked[2].done("the network later");
    await expect(again).resolves.toBe("the network later");
  });

  it("are let go when nobody asked in time, and the next call asks anew", async () => {
    const ahead = allAhead(methods, both, 1_000);
    asked[0].done("old network");
    asked[1].done("old card");

    vi.advanceTimersByTime(999);
    expect(asked.map((one) => one.signal?.aborted)).toEqual([false, false]);
    vi.advanceTimersByTime(1);
    expect(asked.map((one) => one.signal?.aborted)).toEqual([true, true]);

    const got = ahead.methods[NETWORK].run(near);
    expect(asked).toHaveLength(3);
    asked[2].done("new network");
    await expect(got).resolves.toBe("new network");
  });

  it("do not cut, once that time passes, one already taken and still unanswered", async () => {
    const ahead = allAhead(methods, both, 1_000);
    const got = ahead.methods[NETWORK].run(near);

    vi.advanceTimersByTime(5_000);
    expect(asked.map((one) => one.signal?.aborted)).toEqual([false, true]);
    asked[0].done("the network");

    await expect(got).resolves.toBe("the network");
    expect(asked).toHaveLength(2);
  });

  it("are read again once the page wrote, except one already taken", async () => {
    methods = {
      ...methods,
      "store.set": { permission: "store.own", lasting: true, run: async () => null },
    };
    const ahead = allAhead(methods, both, 1_000);
    const taken = ahead.methods[NETWORK].run(near);
    await ahead.methods["store.set"].run({ key: "a", value: 1 });
    expect(asked.map((one) => one.signal?.aborted)).toEqual([false, true]);

    asked[0].done("the network");
    await expect(taken).resolves.toBe("the network");
    const card = ahead.methods[CARD].run({ id: "doc-1" });
    asked[2].done("the card as it is now");
    await expect(card).resolves.toBe("the card as it is now");
    expect(asked).toHaveLength(3);
  });

  it("are all let go by stop", () => {
    const ahead = allAhead(methods, both, 1_000);

    ahead.stop();

    expect(asked.map((one) => one.signal?.aborted)).toEqual([true, true]);
    expect(vi.getTimerCount()).toBe(0);
    void ahead.methods[NETWORK].run(near);
    void ahead.methods[CARD].run({ id: "doc-1" });
    expect(asked).toHaveLength(4);
  });
});
