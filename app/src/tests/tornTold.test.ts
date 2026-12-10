import { beforeEach, describe, expect, it, vi } from "vitest";
import { tellTorn } from "../listening";
import { t } from "../locales";

const ipc = vi.hoisted(() => ({
  answer: (_cmd: string): Promise<unknown> => Promise.resolve(false),
  calls: [] as string[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    ipc.calls.push(cmd);
    return ipc.answer(cmd);
  },
}));

describe("tellTorn", () => {
  beforeEach(() => {
    ipc.calls.length = 0;
  });

  it("notes the localized text when a tail was set aside", async () => {
    ipc.answer = () => Promise.resolve(true);
    const noted = vi.fn();
    await tellTorn(noted);
    expect(ipc.calls).toEqual(["torn_told"]);
    expect(noted).toHaveBeenCalledExactlyOnceWith(t("tornSetAside"));
  });

  it("says nothing when nothing was set aside", async () => {
    ipc.answer = () => Promise.resolve(false);
    const noted = vi.fn();
    await tellTorn(noted);
    expect(noted).not.toHaveBeenCalled();
  });

  it("says nothing and does not throw when the ask fails", async () => {
    ipc.answer = () => Promise.reject(new Error("gone"));
    const noted = vi.fn();
    await expect(tellTorn(noted)).resolves.toBeUndefined();
    expect(noted).not.toHaveBeenCalled();
  });
});
