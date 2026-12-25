import { act, cleanup, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import type { SheetWay } from "../api/pluginSheets";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  answer: (_cmd: string): Promise<unknown> => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return ipc.answer(cmd);
  },
}));

import { adopt, fill, t } from "../locales";
import { setOpen, setRunner } from "../plugins/host";
import { sheetChoices } from "../plugins/pluginChoices";
import { chooseSheet, FOLDER, holderOf, seeWays, useSheetWays } from "../plugins/sheets";
import PluginSheets, { PluginSheetAsk } from "../ui/PluginSheets";

const plugin = (id: string, over: Partial<OpenPlugin> = {}): OpenPlugin => ({
  id,
  name: `Name of ${id}`,
  contributes: {
    commands: [
      { id: "add", title: "Add one" },
      { id: "find", title: "Find one" },
      { id: "quiet", title: "Quiet one" },
    ],
    views: [],
    bars: [],
    blocks: [],
    sheets: [
      { kind: "diary", entry: "diary.html", layout: "days", menu: ["add", "ghost", "find"] },
    ],
  },
  granted: ["ui.sheets-others", "ui.commands"],
  ...over,
});

const way = (over: Partial<SheetWay> = {}): SheetWay => ({
  kind: "diary",
  plugin: "scribe",
  plain: false,
  others: [],
  fresh: [],
  ...over,
});

const called = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const showing = async (ways: SheetWay[], plugins = [plugin("scribe"), plugin("other")]) => {
  setOpen(plugins);
  ipc.answer = (cmd) => Promise.resolve(cmd === "plugin_sheet_ways" ? ways : null);
  await act(() => seeWays(plugins));
};

function Seen() {
  return <p data-testid="seen">{useSheetWays().length}</p>;
}

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
  ipc.answer = () => Promise.resolve(null);
});
afterEach(async () => {
  cleanup();
  setRunner(null);
  setOpen(null);
  await act(() => seeWays([]));
});

describe("what the window learns of who shows the diary and Ideas", () => {
  it("asks Rust only when an open plugin offers a sheet", async () => {
    await act(() => seeWays([plugin("scribe", { granted: ["ui.commands"] })]));

    expect(called("plugin_sheet_ways")).toHaveLength(0);
  });

  it.each([
    ["cards", { id: "file", title: "Files", root: "agents", entry: "card.html" }],
    ["trees", { id: "agents", root: "agents", sections: [], states: [] }],
  ])("asks Rust for a plugin that brings only %s", async (kind, one) => {
    const { contributes } = plugin("board");
    const only = { ...contributes, sheets: [], [kind]: [one] } as OpenPlugin["contributes"];
    ipc.answer = () => Promise.resolve([]);

    await act(() => seeWays([plugin("board", { contributes: only, granted: [`ui.${kind}`] })]));

    expect(called("plugin_sheet_ways")).toHaveLength(1);
  });

  it("keeps what Rust says and who holds each kind", async () => {
    await showing([way(), way({ kind: "ideas", plugin: undefined, plain: true })]);

    expect(holderOf("diary")).toBe("scribe");
    expect(holderOf("ideas")).toBeUndefined();
  });

  it("writes the holder down when nobody is new to tell of", async () => {
    await showing([way({ others: ["other"] })]);

    expect(called("plugin_sheet_told").map((one) => one.args)).toEqual([{ kind: "diary" }]);
  });

  it("writes down only the kinds nobody is new for", async () => {
    await showing([
      way({ others: ["other"], fresh: ["other"] }),
      way({ kind: "ideas", others: ["other"] }),
    ]);

    expect(called("plugin_sheet_told").map((one) => one.args)).toEqual([{ kind: "ideas" }]);
  });

  it("leaves the holder unwritten while someone is new to tell of", async () => {
    await showing([way({ others: ["other"], fresh: ["other"] })]);

    expect(called("plugin_sheet_told")).toHaveLength(0);
  });

  it("forgets every way once no plugin offers a sheet", async () => {
    await showing([way()]);
    render(<Seen />);
    expect(screen.getByTestId("seen").textContent).toBe("1");

    await act(() => seeWays([]));

    expect(screen.getByTestId("seen").textContent).toBe("0");
  });
});

describe("the sheets card in Settings", () => {
  it("draws nothing while no plugin offers a sheet", async () => {
    const { container } = render(<PluginSheets fail={vi.fn()} />);

    expect(container.innerHTML).toBe("");
  });

  it("lists each kind with the plugin that opens it, the others and the common sheet", async () => {
    await showing([way({ others: ["other"] }), way({ kind: "ideas", plugin: undefined })]);
    render(<PluginSheets fail={vi.fn()} />);

    const [diary, ideas] = screen.getAllByRole("combobox") as HTMLSelectElement[];

    expect(diary.value).toBe("scribe");
    expect(
      within(diary)
        .getAllByRole("option")
        .map((one) => one.textContent),
    ).toEqual([t("pluginSheetCommon"), "Name of scribe", "Name of other"]);
    expect(ideas.value).toBe("");
    expect(screen.getByText(t("brainstorm"))).toBeTruthy();
    expect(screen.getByText(t("diary"))).toBeTruthy();
  });

  it("names the row of the agents folder, with none as an option only while nobody shows it", async () => {
    await showing([way({ kind: FOLDER, plugin: undefined, others: ["other"] })]);
    render(<PluginSheets fail={vi.fn()} />);

    expect(screen.getByText(t("agentsName"))).toBeTruthy();
    expect(
      within(screen.getByRole("combobox"))
        .getAllByRole("option")
        .map((one) => one.textContent),
    ).toEqual([t("pluginSheetNobody"), "Name of other"]);

    await showing([way({ kind: FOLDER, plugin: "scribe", others: ["other"] })]);
    expect(
      within(screen.getByRole("combobox"))
        .getAllByRole("option")
        .map((one) => one.textContent),
    ).toEqual(["Name of scribe", "Name of other"]);
  });

  it.each([
    [FOLDER, 1],
    ["diary", 0],
  ])("after a choice for %s reads the rows of the sidebar %i times", async (kind, times) => {
    await showing([way({ kind, others: ["other"] })]);
    render(<PluginSheets fail={vi.fn()} />);
    ipc.answer = (cmd) =>
      Promise.resolve(
        cmd === "plugin_sheet_choose" ? [way({ kind, plugin: "other", others: ["scribe"] })] : [],
      );

    await act(() => chooseSheet(kind, "other"));

    expect(called("plugin_trees")).toHaveLength(times);
  });

  it("hands a kind to the plugin the person picks", async () => {
    await showing([way({ others: ["other"] })]);
    render(<PluginSheets fail={vi.fn()} />);
    ipc.answer = () => Promise.resolve([way({ plugin: "other", others: ["scribe"] })]);

    await userEvent.selectOptions(screen.getByRole("combobox"), "other");

    expect(called("plugin_sheet_choose")[0].args).toEqual({ kind: "diary", plugin: "other" });
    await waitFor(() =>
      expect((screen.getByRole("combobox") as HTMLSelectElement).value).toBe("other"),
    );
    expect(holderOf("diary")).toBe("other");
  });

  it("goes back to the common sheet by choosing none, which sends null", async () => {
    await showing([way({ others: ["other"] })]);
    render(<PluginSheets fail={vi.fn()} />);
    ipc.answer = () =>
      Promise.resolve([way({ plugin: undefined, plain: true, others: ["scribe", "other"] })]);

    await userEvent.selectOptions(screen.getByRole("combobox"), t("pluginSheetCommon"));

    expect(called("plugin_sheet_choose")[0].args).toEqual({ kind: "diary", plugin: null });
    await waitFor(() => expect((screen.getByRole("combobox") as HTMLSelectElement).value).toBe(""));
  });

  it("tells the card what went wrong when Rust refuses", async () => {
    await showing([way({ others: ["other"] })]);
    const fail = vi.fn();
    render(<PluginSheets fail={fail} />);
    ipc.answer = () => Promise.reject({ code: "notAllowed" });

    await userEvent.selectOptions(screen.getByRole("combobox"), "other");

    await waitFor(() => expect(fail).toHaveBeenCalled());
    expect(fail.mock.calls[0][0].card).toBe("pluginSheets");
    expect(holderOf("diary")).toBe("scribe");
  });
});

describe("the question about a plugin that is new", () => {
  const fresh = () => [way({ others: ["other"], fresh: ["other"] })];

  it("asks nothing when nobody is new", async () => {
    await showing([way({ others: ["other"] })]);
    render(<PluginSheetAsk />);

    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("names who opens the kind now and offers to keep it or to use the new one", async () => {
    await showing(fresh());
    render(<PluginSheetAsk />);

    const dialog = await screen.findByRole("dialog");
    expect(within(dialog).getByText(fill("pluginSheetAskTitle", t("diary")))).toBeTruthy();
    expect(within(dialog).getByText(fill("pluginSheetAskNow", "Name of scribe"))).toBeTruthy();
    expect(
      within(dialog).getByRole("button", { name: fill("pluginSheetAskKeep", "Name of scribe") }),
    ).toBeTruthy();
    expect(
      within(dialog).getByRole("button", { name: fill("pluginSheetAskUse", "Name of other") }),
    ).toBeTruthy();
  });

  it("names the common sheet when no plugin opens the kind now", async () => {
    await showing([way({ plugin: undefined, others: ["other"], fresh: ["other"] })]);
    render(<PluginSheetAsk />);

    const dialog = await screen.findByRole("dialog");
    expect(
      within(dialog).getByText(fill("pluginSheetAskNow", t("pluginSheetCommon"))),
    ).toBeTruthy();
  });

  it("says that no plugin shows the agents folder now", async () => {
    await showing([way({ kind: FOLDER, plugin: undefined, others: ["other"], fresh: ["other"] })]);
    render(<PluginSheetAsk />);

    const dialog = await screen.findByRole("dialog");
    expect(within(dialog).getByText(t("pluginSheetAskNobody"))).toBeTruthy();
    expect(within(dialog).getByText(fill("pluginSheetAskTitle", t("agentsName")))).toBeTruthy();
  });

  it("keeps who opens it, tells Rust and closes", async () => {
    await showing(fresh());
    render(<PluginSheetAsk />);
    const dialog = await screen.findByRole("dialog");

    await userEvent.click(
      within(dialog).getByRole("button", { name: fill("pluginSheetAskKeep", "Name of scribe") }),
    );

    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(called("plugin_sheet_told").map((one) => one.args)).toEqual([{ kind: "diary" }]);
    expect(called("plugin_sheet_choose")).toHaveLength(0);
    expect(holderOf("diary")).toBe("scribe");
  });

  it("asks about the next kind once one is answered, never closing it unasked", async () => {
    await showing([
      way({ others: ["other"], fresh: ["other"] }),
      way({ kind: "ideas", others: ["other"], fresh: ["other"] }),
    ]);
    render(<PluginSheetAsk />);
    const first = await screen.findByRole("dialog");
    expect(within(first).getByText(fill("pluginSheetAskTitle", t("diary")))).toBeTruthy();

    await userEvent.click(
      within(first).getByRole("button", { name: fill("pluginSheetAskKeep", "Name of scribe") }),
    );

    const next = await screen.findByText(fill("pluginSheetAskTitle", t("brainstorm")));
    expect(next).toBeTruthy();
    expect(called("plugin_sheet_told").map((one) => one.args)).toEqual([{ kind: "diary" }]);
  });

  it("uses the other one and closes", async () => {
    await showing(fresh());
    render(<PluginSheetAsk />);
    const dialog = await screen.findByRole("dialog");
    ipc.answer = () => Promise.resolve([way({ plugin: "other", others: ["scribe"] })]);

    await userEvent.click(
      within(dialog).getByRole("button", { name: fill("pluginSheetAskUse", "Name of other") }),
    );

    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(called("plugin_sheet_choose")[0].args).toEqual({ kind: "diary", plugin: "other" });
    expect(holderOf("diary")).toBe("other");
  });

  it("shows the error and stays open when Rust fails", async () => {
    await showing(fresh());
    render(<PluginSheetAsk />);
    const dialog = await screen.findByRole("dialog");
    ipc.answer = () => Promise.reject({ code: "notAllowed" });

    await userEvent.click(
      within(dialog).getByRole("button", { name: fill("pluginSheetAskUse", "Name of other") }),
    );

    expect((await screen.findByRole("alert")).textContent).not.toBe("");
    expect(screen.getByRole("dialog")).toBeTruthy();
    expect(holderOf("diary")).toBe("scribe");
  });
});

describe("the commands a sheet adds to the menu of the diary", () => {
  it("are those the holder lists, as it declares them, in its order", async () => {
    await showing([way()]);

    const choices = sheetChoices("diary", vi.fn());

    expect(choices.map((one) => one.label)).toEqual(["Add one", "Find one"]);
    expect(choices.every((one) => one.hint === "Name of scribe")).toBe(true);
  });

  it("run the command of the holder", async () => {
    await showing([way()]);
    const runner = vi.fn().mockResolvedValue(null);
    setRunner(runner);

    sheetChoices("diary", vi.fn())[0].onPick?.();

    expect(runner).toHaveBeenCalledWith("scribe", { command: "add" });
  });

  it("say the plugin did not answer when it fails", async () => {
    await showing([way()]);
    setRunner(vi.fn().mockRejectedValue(new Error("no")));
    const fail = vi.fn();

    sheetChoices("diary", fail)[0].onPick?.();

    await waitFor(() =>
      expect(fail).toHaveBeenCalledWith(fill("pluginNoAnswer", "Name of scribe")),
    );
  });

  it("are none for a plugin that does not hold the kind", async () => {
    await showing([way({ plugin: "other", others: ["scribe"] })]);

    expect(sheetChoices("diary", vi.fn()).map((one) => one.key)).toEqual([
      "plugin:other:add",
      "plugin:other:find",
    ]);
    expect(sheetChoices("ideas", vi.fn())).toEqual([]);
  });

  it("are none when nobody holds the kind", async () => {
    await showing([way({ plugin: undefined, plain: true, others: ["scribe"] })]);

    expect(sheetChoices("diary", vi.fn())).toEqual([]);
  });

  it("are none for a holder without permission for the commands", async () => {
    const quiet = plugin("scribe", { granted: ["ui.sheets-others"] });
    await showing([way()], [quiet]);

    expect(sheetChoices("diary", vi.fn())).toEqual([]);
  });

  it("follow the choice the person makes", async () => {
    await showing([way({ others: ["other"] })]);
    ipc.answer = () => Promise.resolve([way({ plugin: "other", others: ["scribe"] })]);

    await act(() => chooseSheet("diary", "other"));

    expect(sheetChoices("diary", vi.fn())[0].key).toBe("plugin:other:add");
  });
});
