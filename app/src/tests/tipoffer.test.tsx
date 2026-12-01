import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Settings } from "../core";
import { adopt } from "../locales";
import type { Tip } from "../tipCalls";
import { QUIET, useTipOffer, writing } from "../tipOffer";

const core = vi.hoisted(() => ({
  tipDue: vi.fn(),
  tipDone: vi.fn(),
  shortcut: vi.fn(),
  settings: vi.fn(),
  keepSettings: vi.fn(),
}));

vi.mock("../core", () => ({
  shortcut: core.shortcut,
  settings: core.settings,
  keepSettings: core.keepSettings,
}));

vi.mock("../tipCalls", () => ({ tipDue: core.tipDue, tipDone: core.tipDone }));

const due = (id: string, over: Partial<Tip> = {}): Tip => ({
  id,
  agent: "Codex",
  calling: "dollar",
  ...over,
});

const kept = (over: Partial<Settings> = {}): Settings => ({
  quiet: [],
  holds: "everywhere",
  shares: true,
  onlySharedAbove: 50,
  historyDays: 30,
  ...over,
});

const settle = () => act(() => vi.advanceTimersByTimeAsync(2000));

beforeEach(() => {
  vi.useFakeTimers();
  adopt("en");
  core.tipDue.mockReset().mockResolvedValue(null);
  core.tipDone.mockReset().mockResolvedValue(undefined);
  core.shortcut.mockReset().mockResolvedValue("Ctrl+Shift+T");
  core.settings.mockReset().mockResolvedValue(kept());
  core.keepSettings.mockReset().mockImplementation((next: Settings) => Promise.resolve(next));
});

afterEach(() => {
  vi.useRealTimers();
  document.body.innerHTML = "";
});

describe("whether the person is writing", () => {
  it("is not while nothing has the focus", () => {
    expect(writing(null)).toBe(false);
    expect(writing(document.body)).toBe(false);
  });

  it("is while an input, a text area or a select has the focus", () => {
    for (const tag of ["input", "textarea", "select"]) {
      expect(writing(document.createElement(tag))).toBe(true);
    }
  });

  it("is while an editable element has the focus", () => {
    const editor = document.createElement("div");
    Object.defineProperty(editor, "isContentEditable", { value: true });

    expect(writing(editor)).toBe(true);
  });

  it("is not on a button, a link or a plain element", () => {
    for (const tag of ["button", "a", "div", "span"]) {
      expect(writing(document.createElement(tag))).toBe(false);
    }
  });

  it("is not on an element that is not HTML", () => {
    expect(writing(document.createElementNS("http://www.w3.org/2000/svg", "svg"))).toBe(false);
  });

  it("reads the focused element of the page by default", () => {
    const box = document.createElement("input");
    document.body.append(box);

    box.focus();
    expect(writing()).toBe(true);

    box.blur();
    expect(writing()).toBe(false);
  });
});

describe("the offer of a tip", () => {
  it("names the word that silences tips", () => {
    expect(QUIET).toBe("tips");
  });

  it("asks after two seconds and shows what is due", async () => {
    core.tipDue.mockResolvedValue(due("earlier"));
    const { result } = renderHook(() => useTipOffer(true, "a"));

    expect(core.tipDue).not.toHaveBeenCalled();
    await act(() => vi.advanceTimersByTimeAsync(1999));
    expect(core.tipDue).not.toHaveBeenCalled();
    await act(() => vi.advanceTimersByTimeAsync(1));

    expect(core.tipDue).toHaveBeenCalledTimes(1);
    expect(result.current.tip?.id).toBe("earlier");
  });

  it("shows nothing when nothing is due", async () => {
    const { result } = renderHook(() => useTipOffer(true, "a"));

    await settle();

    expect(core.tipDue).toHaveBeenCalledTimes(1);
    expect(result.current.tip).toBeNull();
  });

  it("does not ask again within the hour when the place changes or the window comes back", async () => {
    const { rerender } = renderHook(({ at }) => useTipOffer(true, at), {
      initialProps: { at: "a" },
    });
    await settle();

    rerender({ at: "b" });
    await settle();
    act(() => {
      window.dispatchEvent(new Event("focus"));
    });
    await settle();

    expect(core.tipDue).toHaveBeenCalledTimes(1);
  });

  const HOUR = 60 * 60 * 1000;

  const back = () => {
    act(() => {
      window.dispatchEvent(new Event("focus"));
    });
  };

  it("asks again once the hour is over, when the window comes back", async () => {
    const { result } = renderHook(() => useTipOffer(true, "a"));
    await settle();
    expect(core.tipDue).toHaveBeenCalledTimes(1);

    await act(() => vi.advanceTimersByTimeAsync(HOUR));
    expect(core.tipDue).toHaveBeenCalledTimes(1);
    core.tipDue.mockResolvedValue(due("natural"));
    back();
    await settle();

    expect(core.tipDue).toHaveBeenCalledTimes(2);
    expect(result.current.tip?.id).toBe("natural");
  });

  it("asks again once the hour is over, when the place changes", async () => {
    const { rerender } = renderHook(({ at }) => useTipOffer(true, at), {
      initialProps: { at: "a" },
    });
    await settle();

    await act(() => vi.advanceTimersByTimeAsync(HOUR));
    rerender({ at: "b" });
    await settle();

    expect(core.tipDue).toHaveBeenCalledTimes(2);
  });

  it("does not ask again before the hour is over, however often it is nudged", async () => {
    const { rerender } = renderHook(({ at }) => useTipOffer(true, at), {
      initialProps: { at: "a" },
    });
    await settle();

    await act(() => vi.advanceTimersByTimeAsync(HOUR - 2000 - 1000));
    back();
    rerender({ at: "b" });
    await settle();
    back();
    await settle();

    expect(core.tipDue).toHaveBeenCalledTimes(1);
  });

  it("counts the hour from the last time it asked, even when nothing was due", async () => {
    renderHook(() => useTipOffer(true, "a"));
    await settle();
    await act(() => vi.advanceTimersByTimeAsync(HOUR - 500));
    back();
    await settle();
    expect(core.tipDue).toHaveBeenCalledTimes(1);

    await act(() => vi.advanceTimersByTimeAsync(HOUR));
    back();
    await settle();
    expect(core.tipDue).toHaveBeenCalledTimes(2);
  });

  it("counts the hour from a failed ask too", async () => {
    core.tipDue.mockRejectedValue(new Error("no"));
    renderHook(() => useTipOffer(true, "a"));
    await settle();

    await act(() => vi.advanceTimersByTimeAsync(HOUR - 5000));
    back();
    await settle();
    expect(core.tipDue).toHaveBeenCalledTimes(1);

    await act(() => vi.advanceTimersByTimeAsync(HOUR));
    back();
    await settle();
    expect(core.tipDue).toHaveBeenCalledTimes(2);
  });

  it("does not ask again while a tip is on show, however long it stays", async () => {
    core.tipDue.mockResolvedValue(due("earlier"));
    const { result } = renderHook(() => useTipOffer(true, "a"));
    await settle();
    expect(result.current.tip?.id).toBe("earlier");

    await act(() => vi.advanceTimersByTimeAsync(3 * HOUR));
    back();
    await settle();

    expect(core.tipDue).toHaveBeenCalledTimes(1);
    expect(result.current.tip?.id).toBe("earlier");
  });

  it("does not ask for another tip the moment one is settled", async () => {
    core.tipDue.mockResolvedValue(due("earlier"));
    const { result } = renderHook(() => useTipOffer(true, "a"));
    await settle();

    await act(() => result.current.settle(false));
    back();
    await settle();

    expect(core.tipDue).toHaveBeenCalledTimes(1);
    expect(result.current.tip).toBeNull();
  });

  it("asks for another tip after settling one, once the hour is over", async () => {
    core.tipDue.mockResolvedValue(due("earlier"));
    const { result } = renderHook(() => useTipOffer(true, "a"));
    await settle();
    await act(() => result.current.settle(false));

    await act(() => vi.advanceTimersByTimeAsync(HOUR));
    core.tipDue.mockResolvedValue(due("natural"));
    back();
    await settle();

    expect(core.tipDue).toHaveBeenCalledTimes(2);
    expect(result.current.tip?.id).toBe("natural");
  });

  it("asks again after the hour when the tip it was given could not be shown", async () => {
    core.tipDue.mockResolvedValue(due("nothing"));
    const { result } = renderHook(() => useTipOffer(true, "a"));
    await settle();
    expect(result.current.tip).toBeNull();

    await act(() => vi.advanceTimersByTimeAsync(HOUR));
    core.tipDue.mockResolvedValue(due("earlier"));
    back();
    await settle();

    expect(core.tipDue).toHaveBeenCalledTimes(2);
    expect(result.current.tip?.id).toBe("earlier");
  });

  it("shows nothing for a quick capture when the shortcut cannot be asked", async () => {
    core.shortcut.mockRejectedValue(new Error("no shortcut"));
    core.tipDue.mockResolvedValue(due("quick-capture"));
    const { result } = renderHook(() => useTipOffer(true, "a"));

    await settle();

    expect(core.shortcut).toHaveBeenCalledWith("task");
    expect(result.current.tip).toBeNull();
  });

  it("does not hold the next ask back for a tip it could not show", async () => {
    core.shortcut.mockRejectedValue(new Error("no shortcut"));
    core.tipDue.mockResolvedValue(due("quick-capture"));
    const { result } = renderHook(() => useTipOffer(true, "a"));
    await settle();

    await act(() => vi.advanceTimersByTimeAsync(HOUR));
    core.tipDue.mockResolvedValue(due("palette"));
    back();
    await settle();

    expect(result.current.tip?.id).toBe("palette");
  });

  it("does not ask while not ready, and asks once it is", async () => {
    const { rerender } = renderHook(({ ready }) => useTipOffer(ready, "a"), {
      initialProps: { ready: false },
    });

    await settle();
    expect(core.tipDue).not.toHaveBeenCalled();

    rerender({ ready: true });
    await settle();
    expect(core.tipDue).toHaveBeenCalledTimes(1);
  });

  it("drops the wait when it stops being ready before the two seconds", async () => {
    const { rerender } = renderHook(({ ready }) => useTipOffer(ready, "a"), {
      initialProps: { ready: true },
    });

    await act(() => vi.advanceTimersByTimeAsync(1500));
    rerender({ ready: false });
    await settle();

    expect(core.tipDue).not.toHaveBeenCalled();
  });

  it("starts the wait over when the place changes", async () => {
    const { rerender } = renderHook(({ at }) => useTipOffer(true, at), {
      initialProps: { at: "a" },
    });

    await act(() => vi.advanceTimersByTimeAsync(1500));
    rerender({ at: "b" });
    await act(() => vi.advanceTimersByTimeAsync(1500));
    expect(core.tipDue).not.toHaveBeenCalled();

    await act(() => vi.advanceTimersByTimeAsync(500));
    expect(core.tipDue).toHaveBeenCalledTimes(1);
  });

  it("does not ask while the person is writing, and asks when the window comes back", async () => {
    const box = document.createElement("input");
    document.body.append(box);
    box.focus();
    const { result } = renderHook(() => useTipOffer(true, "a"));

    await settle();
    expect(core.tipDue).not.toHaveBeenCalled();

    box.blur();
    core.tipDue.mockResolvedValue(due("natural"));
    act(() => {
      window.dispatchEvent(new Event("focus"));
    });
    await settle();

    expect(core.tipDue).toHaveBeenCalledTimes(1);
    expect(result.current.tip?.id).toBe("natural");
  });

  it("does not ask while the window is hidden, and asks when it comes back", async () => {
    const visibility = vi.spyOn(document, "visibilityState", "get").mockReturnValue("hidden");
    renderHook(() => useTipOffer(true, "a"));

    await settle();
    expect(core.tipDue).not.toHaveBeenCalled();

    visibility.mockReturnValue("visible");
    act(() => {
      window.dispatchEvent(new Event("focus"));
    });
    await settle();

    expect(core.tipDue).toHaveBeenCalledTimes(1);
    visibility.mockRestore();
  });

  it("asks for the shortcut of a quick capture and nothing else", async () => {
    core.tipDue.mockResolvedValue(due("quick-capture", { agent: null, calling: "said" }));
    const { result } = renderHook(() => useTipOffer(true, "a"));

    await settle();

    expect(core.shortcut).toHaveBeenCalledWith("task");
    expect(result.current.tip?.id).toBe("quick-capture");
  });

  it("does not ask for a shortcut for the other tips", async () => {
    core.tipDue.mockResolvedValue(due("palette"));
    renderHook(() => useTipOffer(true, "a"));

    await settle();

    expect(core.shortcut).not.toHaveBeenCalled();
  });

  it("shows no quick capture when there is no shortcut", async () => {
    core.shortcut.mockResolvedValue(null);
    core.tipDue.mockResolvedValue(due("quick-capture"));
    const { result } = renderHook(() => useTipOffer(true, "a"));

    await settle();

    expect(result.current.tip).toBeNull();
  });

  it("shows nothing for a tip it does not know", async () => {
    core.tipDue.mockResolvedValue(due("nothing"));
    const { result } = renderHook(() => useTipOffer(true, "a"));

    await settle();

    expect(result.current.tip).toBeNull();
  });

  it("stays quiet when asking fails, and does not ask again within the hour", async () => {
    core.tipDue.mockRejectedValue(new Error("no"));
    const { result } = renderHook(() => useTipOffer(true, "a"));

    await settle();
    act(() => {
      window.dispatchEvent(new Event("focus"));
    });
    await settle();

    expect(result.current.tip).toBeNull();
    expect(core.tipDue).toHaveBeenCalledTimes(1);
  });

  it("stops waiting when it is gone", async () => {
    const { unmount } = renderHook(() => useTipOffer(true, "a"));

    unmount();
    await settle();

    expect(core.tipDue).not.toHaveBeenCalled();
  });

  it("stops hearing the window when it is gone", async () => {
    const box = document.createElement("input");
    document.body.append(box);
    box.focus();
    const { unmount } = renderHook(() => useTipOffer(true, "a"));
    await settle();
    box.blur();

    unmount();
    act(() => {
      window.dispatchEvent(new Event("focus"));
    });
    await settle();

    expect(core.tipDue).not.toHaveBeenCalled();
  });
});

describe("settling a tip", () => {
  const shownTip = async () => {
    core.tipDue.mockResolvedValue(due("earlier"));
    const hook = renderHook(() => useTipOffer(true, "a"));
    await settle();
    expect(hook.result.current.tip?.id).toBe("earlier");
    return hook;
  };

  it("takes the tip away and tells the core, for now", async () => {
    const { result } = await shownTip();

    await act(() => result.current.settle(false));

    expect(result.current.tip).toBeNull();
    expect(core.tipDone).toHaveBeenCalledWith("earlier", false);
  });

  it("tells the core when it is for good", async () => {
    const { result } = await shownTip();

    await act(() => result.current.settle(true));

    expect(core.tipDone).toHaveBeenCalledWith("earlier", true);
  });

  it("does nothing when there is no tip", async () => {
    const { result } = renderHook(() => useTipOffer(true, "a"));

    await act(() => result.current.settle(true));

    expect(core.tipDone).not.toHaveBeenCalled();
  });

  it("hands the failure of the core to whoever settled it", async () => {
    const { result } = await shownTip();
    core.tipDone.mockRejectedValue(new Error("disk"));

    await act(async () => {
      await expect(result.current.settle(false)).rejects.toThrow("disk");
    });
    expect(result.current.tip).toBeNull();
  });
});

describe("silencing the tips", () => {
  const shownTip = async () => {
    core.tipDue.mockResolvedValue(due("earlier"));
    const hook = renderHook(() => useTipOffer(true, "a"));
    await settle();
    return hook;
  };

  it("adds tips to what is quiet and takes the tip away", async () => {
    core.settings.mockResolvedValue(kept({ quiet: ["chime"] }));
    const { result } = await shownTip();

    await act(() => result.current.silence());

    expect(result.current.tip).toBeNull();
    expect(core.keepSettings).toHaveBeenCalledTimes(1);
    expect(core.keepSettings.mock.calls[0][0].quiet).toEqual(["chime", "tips"]);
    expect(core.keepSettings.mock.calls[0][0].historyDays).toBe(30);
  });

  it("does not save again when tips are already quiet", async () => {
    core.settings.mockResolvedValue(kept({ quiet: ["tips"] }));
    const { result } = await shownTip();

    await act(() => result.current.silence());

    expect(core.keepSettings).not.toHaveBeenCalled();
  });

  it("hands the failure to save to whoever silenced it", async () => {
    core.keepSettings.mockRejectedValue(new Error("disk"));
    const { result } = await shownTip();

    await act(async () => {
      await expect(result.current.silence()).rejects.toThrow("disk");
    });
    expect(result.current.tip).toBeNull();
  });
});
