import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

const heard = vi.hoisted(() => new Map<string, (said: { payload: unknown }) => void>());
vi.mock("../api/events", () => ({
  onTold: async (word: string, then: (said: { payload: unknown }) => void) => {
    heard.set(word, then);
    return () => heard.delete(word);
  },
}));

import { t } from "../locales";
import GuideReady from "../ui/GuideReady";

const told = async (paper: string) => {
  await vi.waitFor(() => expect(heard.has("guideReady")).toBe(true));
  act(() => heard.get("guideReady")?.({ payload: paper }));
};

describe("the guide written after the welcome", () => {
  afterEach(cleanup);

  it("says nothing until the guide is in", () => {
    render(<GuideReady onReady={vi.fn()} onOpen={vi.fn()} />);

    expect(screen.queryByText(t("guideReady"))).toBeNull();
  });

  it("says it is ready, has the library look again, and opens it only when asked", async () => {
    const ready = vi.fn();
    const open = vi.fn();
    render(<GuideReady onReady={ready} onOpen={open} />);

    await told("guide-0001");

    expect(await screen.findByText(t("guideReady"))).toBeTruthy();
    expect(ready).toHaveBeenCalledTimes(1);
    expect(open, "never opened under the person").not.toHaveBeenCalled();
    await userEvent.click(screen.getByRole("button", { name: t("guideReadyOpen") }));
    expect(open).toHaveBeenCalledWith("guide-0001");
    expect(screen.queryByText(t("guideReady"))).toBeNull();
  });

  it("goes away when put off, opening nothing", async () => {
    const open = vi.fn();
    render(<GuideReady onReady={vi.fn()} onOpen={open} />);
    await told("guide-0001");

    await userEvent.click(await screen.findByRole("button", { name: t("guideReadyLater") }));

    expect(screen.queryByText(t("guideReady"))).toBeNull();
    expect(open).not.toHaveBeenCalled();
  });
});
