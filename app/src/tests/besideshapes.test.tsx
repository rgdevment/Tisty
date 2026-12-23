import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { t, type Word } from "../locales";
import Beside from "../ui/Beside";
import type { RightBar } from "../windowLook";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    if (cmd === "doc_facts") return Promise.resolve({ bytes: 7, pages: 0 });
    if (cmd === "doc_cited_by")
      return Promise.resolve([
        { id: "dev_a-0009", kind: "doc", title: "Viajes", card: false, state: "open", under: [] },
      ]);
    return Promise.resolve(null);
  },
}));

vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => {}) }));

const filed = (id: string, title: string, lang?: string) => ({
  id,
  file: id,
  title,
  lang,
  folder: null,
  archived: false,
  away: false,
});

const hands = {
  folder: vi.fn(),
  tongue: vi.fn(),
  page: vi.fn(),
  head: vi.fn(),
  front: vi.fn(),
  sheets: vi.fn(),
  leaf: vi.fn(),
  landscape: vi.fn(),
  measure: vi.fn(),
  design: vi.fn(),
  task: vi.fn(),
  mother: vi.fn(),
  cited: vi.fn(),
  earlier: vi.fn(),
  apart: vi.fn(),
  copy: vi.fn(),
};

type Group = "index" | "design" | "links" | "facts" | "share";

const NAMED: Record<Group, Word> = {
  index: "outline",
  design: "designIs",
  links: "sideLinks",
  facts: "sideFacts",
  share: "sideShare",
};

// Only the rail keeps links and sharing apart from the facts.
const toldIn = (shape: RightBar, group: Group): Word =>
  NAMED[shape !== "rail" && (group === "links" || group === "share") ? "facts" : group];

const open = async (shape: RightBar, group: Group) => {
  const name = t(toldIn(shape, group));
  if (shape === "tabs") {
    await userEvent.click(screen.getByRole("tab", { name }));
    return within(screen.getByRole("tabpanel", { name }));
  }
  if (shape === "rail") {
    const seat = screen.getByRole("button", { name });
    if (seat.getAttribute("aria-expanded") !== "true") await userEvent.click(seat);
    return within(screen.getByRole("region", { name }));
  }
  const region = screen.queryByRole("region", { name });
  if (region) return within(region);
  const summary = screen.getByText(name, { selector: "summary" });
  const fold = summary.parentElement as HTMLDetailsElement;
  if (!fold.open) await userEvent.click(summary);
  expect(fold.open).toBe(true);
  return within(fold);
};

const unfold = async (shape: RightBar, group: Group, key: string) => {
  await open(shape, group);
  const row = document.querySelector(`details[data-row=${key}]`) as HTMLDetailsElement;
  if (!row.open) await userEvent.click(row.querySelector("summary") as HTMLElement);
  expect(row.open).toBe(true);
  return within(row);
};

const show = async (shape: RightBar) => {
  render(
    <Beside
      shape={shape}
      title="Notas"
      paper="dev_a-0001"
      doc="01DOC"
      body={"---\ntrip: south\n---\n# Notas\n\n#legal"}
      tags={["legal"]}
      kept={0}
      heads={[
        { key: "front", level: 0, text: "", go: hands.front },
        { key: "h", level: 2, text: "Sección", go: hands.head },
      ]}
      pages={[filed("dev_a-0003", "Página")]}
      up={filed("dev_a-0002", "Guía")}
      onPage={hands.page}
      trail={[{ id: "f1", name: "Viajes guardados" } as never]}
      onFolder={hands.folder}
      tongues={[filed("dev_a-0001", "Notas", "es"), filed("dev_a-0004", "Notes", "en")]}
      onTongue={hands.tongue}
      leaf="a4"
      onLeaf={hands.leaf}
      sheets
      landscape={false}
      onSheets={hands.sheets}
      onLandscape={hands.landscape}
      design="own/arena/vino/cafe/lora"
      onDesign={hands.design}
      measure="normal"
      onMeasure={hands.measure}
      making={false}
      onCopy={hands.copy}
      onTakeOut={() => {}}
      onApart={hands.apart}
      onCited={hands.cited}
      onEarlier={hands.earlier}
      withTask={{ id: "01T", title: "Plan the trip", open: true, waits: false }}
      namesTask
      onTask={hands.task}
      onMother={hands.mother}
    />,
  );
  await act(async () => {});
};

beforeEach(() => {
  for (const one of Object.values(hands)) one.mockClear();
});

describe.each<RightBar>(["tabs", "whole", "rail"])("the document's panel as %s", (shape) => {
  const press = (name: string) => userEvent.click(screen.getByRole("button", { name }));

  it("reaches the folder path, the languages, the pages and the outline", async () => {
    await show(shape);
    const index = await open(shape, "index");

    await userEvent.click(index.getByRole("button", { name: "Viajes guardados" }));
    expect(hands.folder).toHaveBeenCalledWith("f1");
    const tongues = within(index.getByRole("group", { name: t("tonguesOf") }));
    await userEvent.click(tongues.getAllByRole("button")[1]);
    expect(hands.tongue).toHaveBeenCalled();
    await userEvent.click(index.getByRole("button", { name: "Sección" }));
    expect(hands.head).toHaveBeenCalled();
    await userEvent.click(index.getByRole("button", { name: "Guía" }));
    await userEvent.click(index.getByRole("button", { name: "Página" }));
    expect(hands.page.mock.calls.map(([one]) => one.id)).toEqual(["dev_a-0002", "dev_a-0003"]);
  });

  it("reaches the sheets, the paper, the width, the colour and a design of its own", async () => {
    await show(shape);
    const design = await open(shape, "design");

    const papers = within(document.querySelector("[data-sheet-choice]") as HTMLElement);
    await userEvent.click(papers.getByRole("button", { name: t("sheetsNone") }));
    expect(hands.sheets).toHaveBeenCalledWith(false);
    await userEvent.click(papers.getByRole("button", { name: t("leafLetter") }));
    expect(hands.leaf).toHaveBeenCalledWith("letter");
    await userEvent.click(design.getByRole("button", { name: t("sheetsAcross") }));
    expect(hands.landscape).toHaveBeenCalledWith(true);
    expect(design.getByRole("group", { name: t("measure") })).toBeTruthy();
    const colour = within(design.getByRole("group", { name: t("sideColor") }));
    await userEvent.click(colour.getByRole("button", { name: t("designFiordo") }));
    expect(hands.design).toHaveBeenCalledWith("fiordo");
    for (const part of ["designSheet", "designHeadings", "designInk", "designFont"] as const)
      expect(design.getByRole("group", { name: t(part) })).toBeTruthy();
  });

  it("reaches the mother task's actions and what cites the document", async () => {
    await show(shape);

    const mother = await unfold(shape, "links", "mother");
    await userEvent.click(mother.getByRole("button", { name: t("motherSee") }));
    expect(hands.task).toHaveBeenCalledWith("01T");
    expect(mother.getByRole("button", { name: t("motherChange") })).toBeTruthy();
    await userEvent.click(mother.getByRole("button", { name: t("motherLetGo") }));
    expect(hands.mother).toHaveBeenCalledWith(null);
    const cited = await unfold(shape, "links", "cited");
    await userEvent.click(cited.getByText("Viajes"));
    expect(hands.cited).toHaveBeenCalled();
  });

  it("reaches the details, the history and the shared row", async () => {
    await show(shape);

    const details = await unfold(shape, "facts", "details");
    expect(details.getByText("#legal")).toBeTruthy();
    await userEvent.click(details.getByRole("button", { name: t("frontEdit") }));
    expect(hands.front).toHaveBeenCalled();
    const history = await unfold(shape, "facts", "earlier");
    await userEvent.click(history.getByRole("button", { name: t("earlierSee") }));
    expect(hands.earlier).toHaveBeenCalled();
    const shared = await unfold(shape, "share", "shared");
    expect(shared.getByRole("button", { name: t("shareIt") })).toBeTruthy();
  });

  it("reaches the export menu and the window of its own", async () => {
    await show(shape);

    await press(t("exportIt"));
    await userEvent.click(screen.getByRole("menuitem", { name: new RegExp(t("copyPlain")) }));
    expect(hands.copy).toHaveBeenCalled();

    await press(t("sideApart"));
    expect(hands.apart).toHaveBeenCalledTimes(1);
  });
});
