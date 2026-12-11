import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { Task } from "../core";
import { perCount, t } from "../locales";
import History, { JournalLink } from "../ui/History";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: { body?: string }) =>
    Promise.resolve(cmd === "note_drawn" ? `<p>${args.body ?? ""}</p>` : null),
}));

const task = (log: { id: string; body: string; by?: string; replaces?: string }[]) =>
  ({
    id: "01A",
    title: "write the report",
    status: "open",
    log: log.map((one) => ({ ...one, at: "2026-10-18 09:00:00", tz: "America/Santiago" })),
  }) as unknown as Task;

describe("what happened to a task", () => {
  it("opens under its words, counting only the entries that say something", async () => {
    render(
      <History
        task={task([
          { id: "1", body: "spoke to accounting" },
          { id: "2", body: "  " },
        ])}
      />,
    );

    const fold = screen.getByText(`${t("history")} · 1`).closest("details");
    expect(fold?.open).toBe(true);
    expect(await screen.findByText("spoke to accounting")).toBeTruthy();
  });

  it("keeps a note another one replaced, marked as such, and leaves the rest unmarked", async () => {
    render(
      <History
        task={task([
          { id: "1", body: "chose CSV" },
          { id: "2", body: "chose XLSX after all", replaces: "1" },
        ])}
      />,
    );

    expect(screen.getByText(`${t("history")} · 2`)).toBeTruthy();
    const old = (await screen.findByText("chose CSV")).closest("li");
    const now = (await screen.findByText("chose XLSX after all")).closest("li");
    expect(old?.textContent).toContain(t("historyReplaced"));
    expect(now?.textContent).not.toContain(t("historyReplaced"));
  });

  it("is not drawn at all while nothing has happened", () => {
    const { container } = render(<History task={task([{ id: "1", body: "" }])} />);

    expect(container.firstChild).toBeNull();
  });
});

describe("a note the agent marked important", () => {
  const marked = (one: Task) =>
    ({ ...one, marks: { "1": { at: "2026-10-18 09:00:00", by: "dev_agent" } } }) as unknown as Task;
  const log = [
    { id: "1", body: "chose CSV for good" },
    { id: "2", body: "a passing word" },
  ];

  it("shows the mark and a button that takes it off by the note's id", async () => {
    const off = vi.fn();
    render(<History task={marked(task(log))} onUnmark={off} />);

    const key = (await screen.findByText("chose CSV for good")).closest("li") as HTMLElement;
    const plain = (await screen.findByText("a passing word")).closest("li") as HTMLElement;
    expect(key.textContent).toContain(t("layerImportant"));
    expect(plain.textContent).not.toContain(t("layerImportant"));
    expect(plain.querySelector("button[type=button]")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: t("layerUnmark") }));

    expect(off).toHaveBeenCalledTimes(1);
    expect(off).toHaveBeenCalledWith("1");
  });

  it("shows neither while nothing is marked", async () => {
    render(<History task={task(log)} onUnmark={vi.fn()} />);

    await screen.findByText("chose CSV for good");
    expect(screen.queryByText(t("layerImportant"), { exact: false })).toBeNull();
    expect(screen.queryByRole("button", { name: t("layerUnmark") })).toBeNull();
  });
});

describe("the link beside a task's page to its journal", () => {
  it("counts the notes and takes you down to them, opened", async () => {
    const shown = task([
      { id: "1", body: "spoke to accounting" },
      { id: "2", body: "sent the report" },
      { id: "3", body: " " },
    ]);
    const reached = vi.fn();
    Element.prototype.scrollIntoView = reached;
    render(
      <>
        <JournalLink task={shown} />
        <History task={shown} />
      </>,
    );
    const fold = screen.getByText(`${t("history")} · 2`).closest("details") as HTMLDetailsElement;
    fold.open = false;

    fireEvent.click(screen.getByRole("button", { name: perCount("journalMany", 2) }));

    expect(fold.open).toBe(true);
    expect(reached).toHaveBeenCalledWith({ block: "start", behavior: "smooth" });
  });

  it("says one note in the singular", () => {
    render(<JournalLink task={task([{ id: "1", body: "spoke to accounting" }])} />);

    expect(screen.getByRole("button", { name: perCount("journalMany", 1) })).toBeTruthy();
  });

  it("is not drawn without a note, nor fails without the journal beneath it", () => {
    const { container } = render(<JournalLink task={task([{ id: "1", body: "" }])} />);
    expect(container.firstChild).toBeNull();

    render(<JournalLink task={task([{ id: "1", body: "alone" }])} />);
    fireEvent.click(screen.getByRole("button", { name: perCount("journalMany", 1) }));
  });
});

describe("two panels open on the same task", () => {
  it("open and reach only the history beside the link pressed", () => {
    const shown = task([{ id: "1", body: "spoke to accounting" }]);
    Element.prototype.scrollIntoView = vi.fn();
    render(
      <>
        <section>
          <JournalLink task={shown} />
          <History task={shown} />
        </section>
        <section>
          <JournalLink task={shown} />
          <History task={shown} />
        </section>
      </>,
    );
    const folds = Array.from(document.querySelectorAll<HTMLDetailsElement>("details"));
    for (const one of folds) one.open = false;

    fireEvent.click(screen.getAllByRole("button", { name: perCount("journalMany", 1) })[1]);

    expect(folds.map((one) => one.open)).toEqual([false, true]);
  });
});
