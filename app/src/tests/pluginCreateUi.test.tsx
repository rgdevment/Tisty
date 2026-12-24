import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { PluginCreate } from "tisty-api";
import { nameOf } from "tisty-diagrams/read";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import { t } from "../locales";
import { setOpen } from "../plugins/host";
import DiagramFinder from "../ui/DiagramFinder";
import DiagramMaking from "../ui/DiagramMaking";
import Picking, { type Picked } from "../ui/Picking";

const found = vi.hoisted(() => ({
  all: [] as { file: string; title: string; section: string; nth: number; source: string }[],
  asked: [] as (string | undefined)[],
  pictured: [] as string[],
}));
const core = vi.hoisted(() => ({
  starts: [] as string[],
  fails: false,
  held: false,
  release: () => {},
}));

vi.mock("../drawing", () => ({
  diagramsEverywhere: (language?: string) => {
    found.asked.push(language);
    return Promise.resolve(found.all);
  },
}));

vi.mock("../plugins/pictures", () => ({
  pictureKey: ({ source }: { source: string }) => source,
  blockPictures: (blocks: { source: string }[]) => {
    found.pictured.push(...blocks.map((one) => one.source));
    return Promise.resolve(new Map(blocks.map((one) => [one.source, { svg: "<svg/>" }])));
  },
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: { start?: string; files?: string[] }) => {
    if (cmd === "plugin_blocks_lent")
      return Promise.resolve(
        Object.fromEntries((args.files ?? []).map((one) => [one, ["charts"]])),
      );
    if (cmd !== "plugin_start") return Promise.resolve(null);
    core.starts.push(args.start ?? "");
    const said = { source: "a\n", fence: "```charts\na\n```" };
    if (core.held)
      return new Promise((done) => {
        core.release = () => done(said);
      });
    return core.fails ? Promise.reject({ code: "notAllowed" }) : Promise.resolve(said);
  },
}));

const chart: PluginCreate = {
  id: "pie",
  title: "New chart",
  language: "charts",
  starts: [
    { id: "blank", title: "Blank", source: "starts/x.mmd" },
    { id: "sales", title: "Sales", source: "starts/y.mmd" },
  ],
};

const plugin: OpenPlugin = {
  id: "charts",
  name: "Charts",
  granted: ["ui.blocks"],
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [{ language: "charts", title: "Bar chart", entry: "b.html" }],
    create: [chart],
  },
};

beforeEach(() => {
  found.all = [{ file: "ab12-0001", title: "Ventas", section: "", nth: 0, source: "bar a\nb\n" }];
  found.asked = [];
  found.pictured = [];
  core.starts = [];
  core.fails = false;
  core.held = false;
  setOpen([plugin]);
});

afterEach(() => setOpen(null));

describe("naming something a plugin makes", () => {
  it("shows the plugin's title and starts, and hands over the start chosen", async () => {
    const make = vi.fn();
    render(<DiagramMaking create={chart} onMake={make} onClose={vi.fn()} />);
    const field = screen.getByLabelText(t("pluginCreateName")) as HTMLInputElement;

    expect(screen.getByRole("dialog", { name: "New chart" })).toBeTruthy();
    expect(field.value).toBe("Blank");
    await userEvent.click(screen.getByLabelText("Sales"));
    expect(field.value).toBe("Sales");
    expect(screen.queryByLabelText(nameOf("mindmap", "en"))).toBeNull();
    fireEvent.keyDown(field, { key: "Enter" });

    expect(make).toHaveBeenCalledWith("Sales", "sales");
  });
});

const shown = (kind: Picked["kind"]) => {
  const put = vi.fn((_: string) => true);
  const heard = { error: vi.fn(), done: vi.fn() };
  render(
    <Picking
      picked={{ kind, at: { x: 40, y: 40 }, put }}
      pages={[]}
      others={[]}
      onMade={vi.fn()}
      onLost={vi.fn()}
      onError={heard.error}
      onDone={heard.done}
    />,
  );
  return { put, ...heard };
};

describe("picking what a plugin's block starts from", () => {
  it("lists the plugin's starts and writes the fence Tisty gave", async () => {
    const { put, done } = shown("create:charts/pie");
    expect(screen.getByRole("menu", { name: "New chart" })).toBeTruthy();

    await userEvent.click(screen.getByRole("menuitem", { name: "Sales" }));

    await waitFor(() => expect(put).toHaveBeenCalledWith("```charts\na\n```"));
    expect(core.starts).toEqual(["sales"]);
    expect(done).toHaveBeenCalled();
  });

  it("keeps the plugin's starts when it closes with the menu open, never Tisty's own", async () => {
    core.fails = true;
    const { put, error } = shown("create:charts/pie");
    act(() => setOpen([]));

    expect(screen.queryByRole("menuitem", { name: nameOf("mindmap", "en") })).toBeNull();
    await userEvent.click(screen.getByRole("menuitem", { name: "Sales" }));

    await waitFor(() => expect(error).toHaveBeenCalled());
    expect(core.starts).toEqual(["sales"]);
    expect(put).not.toHaveBeenCalled();
  });

  it("tells why a start failed and closes without writing", async () => {
    core.fails = true;
    const { put, done, error } = shown("create:charts/pie");

    await userEvent.click(screen.getByRole("menuitem", { name: "Blank" }));

    await waitFor(() => expect(error).toHaveBeenCalledWith({ code: "notAllowed" }));
    expect(done).toHaveBeenCalled();
    expect(put).not.toHaveBeenCalled();
  });

  it("writes one block and stays open while the first start is being read", async () => {
    core.held = true;
    const { put, done } = shown("create:charts/pie");
    const blank = screen.getByRole("menuitem", { name: "Blank" });

    await userEvent.click(blank);
    await userEvent.click(blank);
    await userEvent.click(screen.getByRole("menuitem", { name: "Sales" }));
    fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });
    fireEvent.mouseDown(
      document.querySelector("[aria-hidden='true'][data-keeps-writing]") as Element,
    );

    expect(done).not.toHaveBeenCalled();
    expect(core.starts).toEqual(["blank"]);

    await act(async () => core.release());

    expect(put.mock.calls).toEqual([["```charts\na\n```"]]);
    expect(done).toHaveBeenCalledTimes(1);
  });

  it("reuses an existing block of the plugin's own language", async () => {
    const { put } = shown("create:charts/pie");

    await userEvent.click(screen.getByRole("menuitem", { name: t("pluginCreateExisting") }));
    await userEvent.click(await screen.findByRole("option"));

    expect(found.asked).toEqual(["charts"]);
    expect(put).toHaveBeenCalledWith("```charts\nbar a\nb\n```");
  });
});

describe("finding a block of another language", () => {
  it("asks for that language alone and speaks without diagram words", async () => {
    render(<DiagramFinder create={{ plugin, item: chart }} onPick={vi.fn()} />);

    const rows = await screen.findAllByRole("option");

    expect(found.asked).toEqual(["charts"]);
    expect(rows.map((one) => one.textContent)).toEqual(["VentasNew chart · bar a"]);
    expect(screen.getByLabelText(t("pluginCreateFind"))).toBeTruthy();
    expect(screen.getByRole("listbox", { name: t("pluginCreateExisting") })).toBeTruthy();
    expect(screen.queryByLabelText(t("diagramFind"))).toBeNull();
    await waitFor(() => expect(found.pictured).toEqual(["bar a\nb\n"]));
  });

  it("asks for one picture once the pointer rests, clearing the previous one at once", async () => {
    found.all = ["a", "b", "c"].map((source, nth) => ({
      file: "ab12-0001",
      title: "Ventas",
      section: "",
      nth,
      source,
    }));
    vi.useFakeTimers();
    try {
      render(<DiagramFinder create={{ plugin, item: chart }} onPick={vi.fn()} />);
      await act(() => vi.advanceTimersByTimeAsync(0));
      const rows = screen.getAllByRole("option");

      for (const row of rows.slice(1)) {
        await act(() => vi.advanceTimersByTimeAsync(100));
        fireEvent.mouseEnter(row);
      }
      await act(() => vi.advanceTimersByTimeAsync(179));
      expect(found.pictured).toEqual([]);

      await act(() => vi.advanceTimersByTimeAsync(1));
      expect(found.pictured).toEqual(["c"]);
      expect(document.querySelector("img")).not.toBeNull();

      fireEvent.mouseEnter(rows[0]);
      expect(document.querySelector("img")).toBeNull();
      expect(found.pictured).toEqual(["c"]);
    } finally {
      vi.useRealTimers();
    }
  });

  it("says no document has one yet", async () => {
    found.all = [];
    render(<DiagramFinder create={{ plugin, item: chart }} onPick={vi.fn()} />);

    expect(await screen.findByText(t("pluginCreateNoneYet"))).toBeTruthy();
  });
});
