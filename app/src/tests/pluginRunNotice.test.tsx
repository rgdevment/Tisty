import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { PluginRun } from "../api/plugins";

type Hear = (event: { payload: readonly PluginRun[] }) => void;

const rust = vi.hoisted(() => ({
  hear: undefined as unknown,
  off: vi.fn(),
  now: vi.fn(),
  stop: vi.fn(),
}));

vi.mock("../api/plugins", () => ({ pluginRuns: rust.now, pluginRunStop: rust.stop }));
vi.mock("../api/events", () => ({
  onTold: (word: string, hear: unknown) => {
    if (word === "pluginRuns") rust.hear = hear;
    return Promise.resolve(rust.off);
  },
}));

import { fill, t } from "../locales";
import { askPerson } from "../plugins/asking";
import PluginRunning from "../plugins/PluginRunning";
import PluginAsking from "../ui/PluginAsking";

const TIDY: PluginRun = { run: "R1", plugin: "acme", name: "Acme", script: "tidy.sh" };
const SORT: PluginRun = { run: "R2", plugin: "zeta", name: "Zeta", script: "sort.py" };

const tell = (...running: PluginRun[]) => act(() => (rust.hear as Hear)({ payload: running }));

const stopOf = (one: PluginRun) =>
  screen.getByRole("button", { name: fill("pluginRunningStopThis", one.script, one.name) });

async function shown() {
  const rendered = render(<PluginRunning />);
  await act(async () => undefined);
  return rendered;
}

beforeEach(() => {
  rust.now.mockReset().mockResolvedValue([]);
  rust.stop.mockReset().mockResolvedValue(undefined);
  rust.off.mockClear();
});
afterEach(cleanup);

describe("the notice of a script that runs", () => {
  it("is not there while nothing runs", async () => {
    const { container } = await shown();
    expect(container.innerHTML).toBe("");
    expect(document.querySelector("[data-plugin-running]")).toBeNull();
  });

  it("names the plugin and the script, in Tisty's own colours, until Rust says it ended", async () => {
    await shown();
    tell(TIDY);

    const notice = screen.getByRole("status");
    expect(notice.textContent).toContain(fill("pluginRunning", "Acme"));
    expect(notice.textContent).toContain("tidy.sh");
    expect(notice.closest(".tisty-own")).not.toBeNull();

    tell();
    expect(screen.queryByRole("status")).toBeNull();
  });

  it("stops the one pressed by the name Rust gave it, and no other", async () => {
    await shown();
    tell(TIDY, SORT);

    await userEvent.click(stopOf(SORT));

    expect(rust.stop).toHaveBeenCalledExactlyOnceWith("R2");
    expect(stopOf(TIDY).textContent).toBe(t("pluginRunningStop"));
  });

  it("stays, saying it is stopping, until Rust says it ended, and asks once", async () => {
    await shown();
    tell(TIDY);

    await userEvent.click(stopOf(TIDY));
    const stopping = screen.getByRole("button", { name: t("pluginRunningStopping") });
    expect(document.activeElement).toBe(stopping);
    await userEvent.click(stopping);

    expect(rust.stop).toHaveBeenCalledOnce();
    tell();
    expect(screen.queryByRole("button")).toBeNull();
  });

  it("is stopped by the keyboard", async () => {
    await shown();
    tell(TIDY);

    await userEvent.tab();
    expect(document.activeElement).toBe(stopOf(TIDY));
    await userEvent.keyboard("{Enter}");

    expect(rust.stop).toHaveBeenCalledExactlyOnceWith("R1");
  });

  it("is stopped while another plugin's question is open, which stays", async () => {
    vi.stubGlobal("IntersectionObserver", undefined);
    render(
      <>
        <PluginRunning />
        <PluginAsking />
      </>,
    );
    await act(async () => undefined);
    tell(TIDY);
    const halt = new AbortController();
    const script = { name: "sort.py", with: "python", script: "x", lines: 1, seconds: 9 };
    let answered: Promise<unknown> = Promise.resolve();
    act(() => {
      answered = askPerson(
        { kind: "process", plugin: "Zeta", from: { id: "zeta" }, ...script },
        async () => undefined,
        halt.signal,
      );
    });
    expect(screen.getByRole("dialog")).toBeTruthy();
    const stop = stopOf(TIDY);
    expect(stop.closest("[inert]")).toBeNull();

    await userEvent.click(stop);

    expect(rust.stop).toHaveBeenCalledExactlyOnceWith("R1");
    expect(screen.getByRole("dialog")).toBeTruthy();
    act(() => halt.abort());
    await expect(answered).resolves.toBeNull();
    vi.unstubAllGlobals();
  });

  it("says a stop that failed did, and lets the person try again", async () => {
    rust.stop.mockRejectedValueOnce("notAllowed");
    await shown();
    tell(TIDY);

    await userEvent.click(stopOf(TIDY));
    expect(screen.getByRole("status").textContent).toContain(t("pluginRunningNotStopped"));
    await userEvent.click(stopOf(TIDY));

    expect(rust.stop).toHaveBeenCalledTimes(2);
    expect(screen.getByRole("status").textContent).not.toContain(t("pluginRunningNotStopped"));
  });

  it("shows what already ran when the window loads", async () => {
    rust.now.mockResolvedValue([TIDY]);
    await shown();
    expect(screen.getByRole("status").textContent).toContain("tidy.sh");
  });

  it("goes by what Rust told, not by an older answer that comes after", async () => {
    let answer: (now: readonly PluginRun[]) => void = () => undefined;
    rust.now.mockReturnValue(
      new Promise((done) => {
        answer = done;
      }),
    );
    await shown();
    tell();
    await act(async () => answer([TIDY]));

    expect(screen.queryByRole("status")).toBeNull();
  });

  it("hears no more once it is gone", async () => {
    const { unmount } = await shown();
    unmount();
    await act(async () => undefined);
    expect(rust.off).toHaveBeenCalledOnce();
  });
});
