import { act, renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { adopt, locale } from "../locales";
import { useSnapshot } from "../snapshotting";

const core = vi.hoisted(() => ({
  title: "write the report",
  locale: "en",
  held: null as Promise<void> | null,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    if (cmd === "settle_in") return Promise.resolve({ ran: false, brought: false, agrees: true });
    if (cmd !== "snapshot") return Promise.resolve(null);
    const said = {
      tasks: [{ id: "01A", title: core.title }],
      total: 1,
      lists: [],
      locale: core.locale,
      agents: {},
    };
    return (core.held ?? Promise.resolve()).then(() => said);
  },
}));

beforeEach(() => {
  core.title = "write the report";
  core.locale = "en";
  core.held = null;
  adopt("en");
});

const opened = async () => {
  const hands = {
    seen: { named: "tasks" } as const,
    reach: 20,
    acted: { current: null },
    setError: vi.fn(),
  };
  const hook = renderHook(() => useSnapshot(hands));
  await waitFor(() => expect(hook.result.current.data).not.toBeNull());
  return hook;
};

describe("the snapshot the window holds", () => {
  it("keeps the same object when the core answers the same again", async () => {
    const hook = await opened();
    const first = hook.result.current.data;

    await act(async () => hook.result.current.load());

    expect(hook.result.current.data).toBe(first);
  });

  it("holds the new object as soon as the answer differs", async () => {
    const hook = await opened();
    const first = hook.result.current.data;

    core.title = "write the other report";
    await act(async () => hook.result.current.load());

    await waitFor(() => expect(hook.result.current.data).not.toBe(first));
    expect(hook.result.current.data?.tasks[0].title).toBe("write the other report");
  });

  it("never undoes a language chosen while its answer was on the way, and takes the next one", async () => {
    const hook = await opened();
    let arrive = () => {};
    core.held = new Promise((done) => {
      arrive = done;
    });
    act(() => hook.result.current.load());

    act(() => adopt("es"));
    await act(async () => arrive());
    expect(locale()).toBe("es");

    core.held = null;
    core.locale = "fr";
    await act(async () => hook.result.current.load());
    await waitFor(() => expect(locale()).toBe("fr"));
  });
});
