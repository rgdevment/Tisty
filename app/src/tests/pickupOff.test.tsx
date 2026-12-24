import { render, renderHook, screen, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { actions } from "../commanding";
import type { Hands } from "../docMenus";
import { adopt, t } from "../locales";
import { useRelayWaiting } from "../ui/pickingUp";
import SideRail from "../ui/SideRail";
import SideTasks from "../ui/SideTasks";
import type { Chosen } from "../views";

vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  PICK_UP_AND_RELAY: false,
  PLUGINS: false,
}));
const wire = vi.hoisted(() => ({ invoke: vi.fn(), relayCard: vi.fn(), listen: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => {
    wire.invoke(...args);
    return Promise.resolve([]);
  },
}));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (...args: unknown[]) => {
    wire.listen(...args);
    return Promise.resolve(() => undefined);
  },
}));
vi.mock("../relaying", async (real) => ({
  ...(await real<typeof import("../relaying")>()),
  relayCard: (...args: unknown[]) => {
    wire.relayCard(...args);
    return Promise.resolve({ rows: [], older: 0 });
  },
}));

beforeEach(() => {
  adopt("en");
  localStorage.clear();
  wire.invoke.mockClear();
  wire.relayCard.mockClear();
  wire.listen.mockClear();
});

describe("with Pick up and relay hidden", () => {
  it("keeps seven cells in the views nav, none of them Pick up", () => {
    render(
      <SideTasks
        counts={{}}
        lists={[]}
        tags={[]}
        chosen={{ named: "tasks" } as Chosen}
        leaning="docs"
        onLean={vi.fn()}
        onChoose={vi.fn()}
        query=""
        onSearch={vi.fn()}
        pickup={3}
      />,
    );
    const nav = screen.getByRole("navigation", { name: t("tasksViews") });

    expect(nav.className).toContain("grid-cols-7");
    expect(nav.className).not.toContain("grid-cols-8");
    expect(within(nav).getAllByRole("button")).toHaveLength(7);
    expect(within(nav).queryByRole("button", { name: new RegExp(t("pickup")) })).toBeNull();
  });

  it("leaves Pick up out of the folded sidebar", () => {
    render(
      <SideRail
        lists={[]}
        papers={{ folders: [], docs: [] }}
        counts={{}}
        chosen={{ named: "tasks" } as Chosen}
        onChoose={vi.fn()}
        onReveal={vi.fn()}
        pickup={4}
      />,
    );

    expect(screen.queryByRole("button", { name: new RegExp(t("pickup")) })).toBeNull();
  });

  it("leaves Pick up out of the palette", () => {
    const hands = {
      papers: { folders: [], docs: [] },
      showing: null,
      newDoc: vi.fn(),
      newDiagram: vi.fn(),
      bringIn: vi.fn(),
      makeFolder: vi.fn(),
      parcels: { takeParcel: vi.fn(), packUp: vi.fn() },
    } as unknown as Hands;
    const all = actions({
      chosen: { named: "tasks" },
      here: null,
      hands,
      board: "board-file",
      folded: false,
      choose: vi.fn(),
      library: vi.fn(),
      diary: vi.fn(),
      capture: vi.fn(),
      find: vi.fn(),
      fold: vi.fn(),
    });

    expect(all.map((one) => one.label)).not.toContain("Pick up");
    expect(all.some((one) => one.key === "pickup")).toBe(false);
  });

  it("does not ask for relays, listen for them or count anything waiting", async () => {
    const { result, rerender } = renderHook(({ open }) => useRelayWaiting(open), {
      initialProps: { open: false },
    });
    rerender({ open: true });
    await Promise.resolve();
    await Promise.resolve();

    expect(result.current).toBe(0);
    expect(wire.relayCard).not.toHaveBeenCalled();
    expect(wire.invoke).not.toHaveBeenCalled();
    expect(wire.listen).not.toHaveBeenCalled();
  });
});
