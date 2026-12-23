import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { cloneElement } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Filed } from "../core";
import { fill, t } from "../locales";
import type { WithTask } from "../mothers";
import Beside from "../ui/Beside";
import TaskDocs from "../ui/TaskDocs";

const store = vi.hoisted(() => ({
  files: [] as string[],
  offered: [] as { id: string; title: string; holds?: string }[],
  sent: [] as { cmd: string; args: unknown }[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: unknown) => {
    store.sent.push({ cmd, args });
    switch (cmd) {
      case "doc_facts":
        return Promise.resolve({ bytes: 7, pages: 0 });
      case "docs_with_task":
        return Promise.resolve(store.files);
      case "mothers_offered":
        return Promise.resolve(store.offered);
      default:
        return Promise.resolve(null);
    }
  },
}));

beforeEach(() => {
  store.files = [];
  store.offered = [];
  store.sent = [];
});

const mother = (more: Partial<WithTask> = {}): WithTask => ({
  id: "01T",
  title: "Plan the trip",
  open: true,
  waits: false,
  ...more,
});

const beside = (more: Record<string, unknown> = {}) =>
  cloneElement(
    <Beside
      shape="tabs"
      title="Notas"
      paper="dev_a-0001"
      body="# Notas"
      tags={[]}
      kept={0}
      heads={[]}
      pages={[]}
      leaf="a4"
      onLeaf={() => {}}
      making={false}
      onCopy={() => {}}
      onTakeOut={() => {}}
      onApart={() => {}}
    />,
    more,
  );

const shown = async (more: Record<string, unknown>) => {
  const view = render(beside(more));
  await act(async () => {});
  await userEvent.click(screen.getByRole("tab", { name: t("sideFacts") }));
  return view;
};

describe("the parent task of a document, in its column", () => {
  it("shows nothing for a document that names none and cannot", async () => {
    await shown({});
    expect(screen.queryByText(t("motherTask"))).toBeNull();
  });

  it("shows the task, what it means for the document, and lets the person see it", async () => {
    const onTask = vi.fn();
    await shown({ withTask: mother(), namesTask: true, onTask, onMother: vi.fn() });

    expect(screen.getByText(t("motherTask"))).toBeTruthy();
    expect(screen.getByText("Plan the trip")).toBeTruthy();
    expect(screen.getByText(t("motherOpen"))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t("motherSee") }));
    expect(onTask).toHaveBeenCalledWith("01T");
  });

  it("says a closed task whose line the document came after still waits", async () => {
    await shown({
      withTask: mother({ open: false, waits: true }),
      namesTask: true,
      onMother: vi.fn(),
    });
    expect(screen.getByText(t("motherWaits"))).toBeTruthy();
  });

  it("says a closed task took the document, and no longer offers to change it", async () => {
    await shown({
      withTask: mother({ open: false }),
      namesTask: true,
      onTask: vi.fn(),
      onMother: vi.fn(),
    });
    expect(screen.getByText(t("motherGone"))).toBeTruthy();
    expect(screen.queryByRole("button", { name: t("motherChange") })).toBeNull();
    expect(screen.queryByRole("button", { name: t("motherLetGo") })).toBeNull();
  });

  it("lets the person let the task go", async () => {
    const onMother = vi.fn();
    await shown({ withTask: mother(), namesTask: true, onTask: vi.fn(), onMother });
    await userEvent.click(screen.getByRole("button", { name: t("motherLetGo") }));
    expect(onMother).toHaveBeenCalledWith(null);
  });

  it("offers naming a task when the document names none, and hands over the one picked", async () => {
    const onMother = vi.fn();
    store.offered = [
      { id: "01A", title: "Cook" },
      { id: "01B", title: "Plan the trip", holds: "Itinerary" },
    ];
    await shown({ namesTask: true, onMother });

    expect(screen.getByText(t("motherNone"))).toBeTruthy();
    expect(screen.getByText(t("motherNoneShort"))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t("motherName") }));
    await waitFor(() => expect(store.sent.some((one) => one.cmd === "mothers_offered")).toBe(true));
    expect(store.sent.find((one) => one.cmd === "mothers_offered")?.args).toEqual({
      doc: "dev_a-0001",
    });

    expect(await screen.findByTitle(fill("motherHolds", "Itinerary"))).toBeTruthy();
    expect(screen.getByText(t("motherHoldsFoot"))).toBeTruthy();
    await userEvent.click(await screen.findByText("Cook"));
    expect(onMother).toHaveBeenCalledWith("01A");
  });

  it("does not offer naming a task to a document that cannot name one", async () => {
    await shown({ namesTask: false, onMother: vi.fn() });
    expect(screen.queryByText(t("motherTask"))).toBeNull();
  });
});

const doc = (file: string, more: Partial<Filed> = {}) =>
  ({ id: `id-${file}`, file, title: file, away: false, archived: false, ...more }) as Filed;

describe("the documents that go with a task", () => {
  it("lists what the task holds, in the order the core gave, and marks the one in the archive", async () => {
    store.files = ["b-0002", "a-0001", "c-0003"];
    const onDoc = vi.fn();
    render(
      <TaskDocs
        task="01T"
        papers={[
          doc("a-0001", { title: "Alpha" }),
          doc("b-0002", { title: "Beta", away: true, goneWithTask: true }),
          doc("z-0009", { title: "Unrelated" }),
        ]}
        onDoc={onDoc}
      />,
    );

    expect(await screen.findByText(t("taskDocument"))).toBeTruthy();
    const rows = screen.getAllByRole("button");
    expect(rows.map((one) => one.textContent)).toEqual([
      expect.stringContaining("Beta"),
      expect.stringContaining("Alpha"),
    ]);
    expect(screen.getByText(fill("citedUnder", t("taskDocumentAway")))).toBeTruthy();
    expect(store.sent.find((one) => one.cmd === "docs_with_task")?.args).toEqual({ id: "01T" });

    await userEvent.click(rows[1]);
    expect(onDoc).toHaveBeenCalledWith("a-0001");
  });

  it("shows nothing when no document goes with the task", async () => {
    const { container } = render(<TaskDocs task="01T" papers={[doc("a-0001")]} />);
    await act(async () => {});
    expect(screen.queryByText(t("taskDocument"))).toBeNull();
    expect(container.textContent).toBe("");
  });
});
