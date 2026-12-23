import { act, cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { BlockShowing } from "../api/app";
import BlockWindow from "../plugins/BlockWindow";
import { BridgeRefusal } from "../plugins/bridge";
import {
  answers,
  framing,
  listening,
  mounts,
  plugin,
  pluginBlock,
  reset,
  tells,
} from "./blockWindowStubs";

vi.mock("../api/plugins", async () => (await import("./blockWindowStubs")).apiPlugins);
vi.mock("../api/events", async (original) =>
  (await import("./blockWindowStubs")).apiEvents(await original()),
);
vi.mock("@tauri-apps/api/window", async () => (await import("./blockWindowStubs")).tauriWindow);
vi.mock("../plugins/frame", async (original) =>
  (await import("./blockWindowStubs")).pluginFrame(await original()),
);

beforeEach(reset);
afterEach(() => cleanup());

describe("BlockWindow asked for its last words", () => {
  const shown = (): BlockShowing => ({
    kind: "block",
    paper: { id: "", file: "f.md", title: "Doc", place: "" },
    source: "one",
    language: "chart",
    window: "window.html",
    plugin: plugin(["ui.blocks"], "window.html"),
    asks: false,
  });
  const told = () => pluginBlock.mock.calls.map(([asked]) => asked);
  const heard = (round: number) => ({ kind: "heard", round });
  beforeEach(() => vi.useFakeTimers({ shouldAdvanceTime: true }));
  afterEach(() => vi.useRealTimers());
  const settle = () => act(() => vi.advanceTimersByTimeAsync(20));
  const leaving = async (round = 7) => {
    await act(async () => {
      tells("blockLeaving", round);
    });
    await settle();
  };
  const spoken = (answer: () => Promise<unknown>) => {
    render(<BlockWindow shown={shown()} />);
    mounts[0].bridge.heard = true;
    mounts[0].call.mockImplementation(answer);
  };
  const pinged = () => expect(mounts[0].call).toHaveBeenCalledExactlyOnceWith("ping", null, 2_000);

  it("says that it answers once it listens, and not when it went before that", async () => {
    render(<BlockWindow shown={shown()} />);
    expect(answers).not.toHaveBeenCalled();
    await settle();
    expect(answers).toHaveBeenCalledOnce();

    render(<BlockWindow shown={shown()} />).unmount();
    await settle();
    expect(answers).toHaveBeenCalledOnce();
  });

  it("is heard at once when its page never spoke", async () => {
    render(<BlockWindow shown={shown()} />);
    await leaving();
    expect(told()).toEqual([heard(7)]);
    expect(mounts[0].call).not.toHaveBeenCalled();
  });

  it("is heard at once when its frame had already stopped", async () => {
    render(<BlockWindow shown={shown()} />);
    Object.assign(mounts[0].bridge, { heard: true, stopped: true });
    await leaving();
    expect(told()).toEqual([heard(7)]);
    expect(mounts[0].call).not.toHaveBeenCalled();
  });

  it("is heard with the round asked, only once its page answers", async () => {
    let answer = () => {};
    spoken(
      () =>
        new Promise<void>((done) => {
          answer = done;
        }),
    );
    await leaving(31);
    pinged();
    expect(told()).toEqual([]);
    answer();
    await settle();
    expect(told()).toEqual([heard(31)]);
  });

  it("counts a page that answers it does not know the question", async () => {
    spoken(() => Promise.reject(new BridgeRefusal("failed")));
    await leaving();
    pinged();
    expect(told()).toEqual([heard(7)]);
  });

  it.each(["timeout", "busy"] as const)("is never heard when asking ends in %s", async (code) => {
    spoken(() => Promise.reject(new BridgeRefusal(code)));
    await leaving();
    pinged();
    expect(told()).toEqual([]);
  });

  it("is heard when its frame stops while being asked, as it holds nothing any more", async () => {
    spoken(async () => {
      mounts[0].bridge.stopped = true;
      throw new BridgeRefusal("stopped");
    });
    await leaving();
    pinged();
    expect(told()).toEqual([{ kind: "heard", round: 7 }]);
  });

  it("stops listening when the window goes", async () => {
    const { unmount } = render(<BlockWindow shown={shown()} />);
    await settle();
    expect([...listening].map((one) => one.word)).toContain("blockLeaving");
    unmount();
    await settle();
    expect([...listening].map((one) => one.word)).not.toContain("blockLeaving");
  });

  const page = () => {
    framing.overAPort = true;
    render(<BlockWindow shown={shown()} />);
    const port = mounts[0].page as MessagePort;
    const got: { id: number; method?: string }[] = [];
    port.onmessage = ({ data }) => got.push(JSON.parse(data));
    const say = (message: object) =>
      port.postMessage(JSON.stringify({ jsonrpc: "2.0", ...message }));
    const asked = async () => {
      await vi.waitFor(() => expect(got.some((one) => one.method === "ping")).toBe(true));
      return got.find((one) => one.method === "ping")?.id as number;
    };
    say({ id: 1, method: "block.get" });
    return { say, asked, close: () => port.close() };
  };

  it("is heard only after Tisty was told of the words held just before the answer", async () => {
    let carried = () => {};
    pluginBlock.mockImplementation((one: { kind: string }) =>
      one.kind === "unsaved"
        ? new Promise<void>((done) => {
            carried = done;
          })
        : Promise.resolve(null),
    );
    const { say, asked, close } = page();
    await settle();
    await leaving();
    const id = await asked();
    say({ id: 2, method: "block.hold", params: { source: "typed" } });
    say({ id, result: null });
    await settle();
    expect(told()).toEqual([{ kind: "unsaved", unsaved: true }]);
    await act(async () => carried());
    await settle();
    expect(told()).toEqual([{ kind: "unsaved", unsaved: true }, heard(7)]);
    close();
  });

  it("is never heard when a page that spoke stays silent past the wait", async () => {
    const { asked, close } = page();
    await settle();
    await leaving();
    await asked();
    await act(() => vi.advanceTimersByTimeAsync(5_000));
    expect(told()).toEqual([]);
    close();
  });
});
