import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { perCount, t } from "../locales";

const heard = vi.hoisted(() => new Map<string, (said: { payload: unknown }) => void>());
vi.mock("../api/events", async (original) => ({
  ...(await original<typeof import("../api/events")>()),
  onTold: async (word: string, then: (said: { payload: unknown }) => void) => {
    heard.set(word, then);
    return () => heard.delete(word);
  },
}));

import PluginWrote from "../plugins/PluginWrote";
import { dismissed, told } from "../plugins/wrote";
import CornerStack, { InCorner } from "../ui/CornerStack";
import GuideReady from "../ui/GuideReady";

afterEach(() => {
  cleanup();
  act(() => dismissed("kanban-board"));
});

describe("the notices of the corner", () => {
  it("pile up in one place, whoever says them", async () => {
    const seen = render(
      <CornerStack>
        <GuideReady onReady={vi.fn()} onOpen={vi.fn()} />
        <PluginWrote />
      </CornerStack>,
    );
    await vi.waitFor(() => expect(heard.has("guideReady")).toBe(true));
    act(() => heard.get("guideReady")?.({ payload: "guide-0001" }));
    act(() => told("kanban-board", "T1"));

    const notes = screen.getAllByRole("status");
    expect(notes.map((one) => one.textContent)).toEqual([
      expect.stringContaining(t("guideReady")),
      expect.stringContaining(perCount("pluginWrote", 1, { name: "kanban-board" })),
    ]);
    const corner = seen.container.querySelector("[data-corner]");
    expect(notes.map((one) => one.parentElement)).toEqual([corner, corner]);
  });

  it("take in a notice with a look of its own", () => {
    const seen = render(
      <CornerStack>
        <InCorner>
          <p>Raised</p>
        </InCorner>
      </CornerStack>,
    );

    expect(screen.getByText("Raised").parentElement).toBe(
      seen.container.querySelector("[data-corner]"),
    );
  });
});
