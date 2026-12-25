import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Rules, DocumentTypes as Told, TypeRow } from "../api/documentTypes";
import { adopt, fill, t } from "../locales";
import type { Run } from "../ui/Card";
import DocumentTypes from "../ui/DocumentTypes";
import { IDLE } from "../ui/working";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  told: null as unknown,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return Promise.resolve(ipc.told);
  },
}));

const quietly: Run = (_card, work, then) => {
  void (typeof work === "function" ? work() : work).then(then);
};

const COMMON: Rules = {
  agents: "open",
  share: "yes",
  plugins: "visible",
  indices: ["brain", "alike", "review", "forgotten"],
  notes: true,
};

const row = (over: Partial<TypeRow>): TypeRow => ({
  kind: "kanban-board/minutes",
  title: null,
  titles: {},
  plugin: "Kanban",
  proposed: null,
  decided: false,
  rules: COMMON,
  ...over,
});

const told = (types: TypeRow[], over: Partial<Told> = {}): Told => ({
  types,
  from: null,
  behind: [],
  ...over,
});

const shown = async (said: Told) => {
  ipc.told = said;
  render(<DocumentTypes busy={IDLE} quietly={quietly} fail={vi.fn()} />);
  await screen.findByText(t("docTypesWhy"));
  if (said.types.length > 0) await screen.findByText(said.types[0].kind);
};

const opened = async (label: string) => {
  await userEvent.click(screen.getByRole("button", { name: label }));
  return screen.findByText(t("docTypeTitle"));
};

const asked = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
});

describe("the types of document in Settings", () => {
  it("lists each type with the plugin it comes from and says an undecided one is common", async () => {
    await shown(told([row({}), row({ kind: "zeta/ticket", plugin: "Zeta" })]));

    expect(screen.getByText("kanban-board/minutes")).toBeTruthy();
    expect(screen.getByText(fill("docTypeOf", "Kanban"))).toBeTruthy();
    expect(screen.getByText(fill("docTypeOf", "Zeta"))).toBeTruthy();
    expect(screen.getAllByText(t("docTypeCommon"))).toHaveLength(2);
  });

  it("says a type nobody declares here now is away and still lets the person change it", async () => {
    await shown(
      told([row({ plugin: null, decided: true, rules: { ...COMMON, agents: "closed" } })]),
    );

    expect(screen.getByText(t("docTypeAway"))).toBeTruthy();
    const change = screen.getByRole("button", {
      name: `${t("docTypeChange")} kanban-board/minutes`,
    }) as HTMLButtonElement;
    expect(change.disabled).toBe(false);
  });

  it("sums up in one line what was decided", async () => {
    const rules: Rules = { ...COMMON, agents: "ask", share: "never", plugins: "own" };
    await shown(told([row({ decided: true, rules })]));

    expect(
      screen.getByText("Agents ask you · Never shared · Only their plugin sees them"),
    ).toBeTruthy();
  });

  it("draws nothing while no plugin declares any", async () => {
    ipc.told = told([]);
    const { container } = render(<DocumentTypes busy={IDLE} quietly={quietly} fail={vi.fn()} />);
    await waitFor(() => expect(asked("document_types")).toHaveLength(1));
    expect(container.innerHTML).toBe("");
  });

  it("says from when it can be decided and holds the button back until then", async () => {
    await shown(told([row({})], { from: "2027-02-01T00:00:00Z" }));

    expect(screen.getByText(fill("docTypesFrom", "February 1, 2027"))).toBeTruthy();
    const button = screen.getByRole("button", {
      name: `${t("docTypeDecide")} kanban-board/minutes`,
    }) as HTMLButtonElement;
    expect(button.disabled).toBe(true);
  });

  it("names the computers still behind and holds the button back", async () => {
    await shown(told([row({})], { behind: ["Portátil", "Torre"] }));

    expect(screen.getByText(fill("docTypesBehind", "«Portátil», «Torre»"))).toBeTruthy();
    const button = screen.getByRole("button", {
      name: `${t("docTypeDecide")} kanban-board/minutes`,
    }) as HTMLButtonElement;
    expect(button.disabled).toBe(true);
  });

  it("marks what the plugin proposes and takes all of it on a click", async () => {
    const proposed: Partial<Rules> = {
      agents: "closed",
      share: "never",
      plugins: "own",
      indices: ["brain"],
      notes: false,
    };
    await shown(told([row({ proposed })]));
    await opened(`${t("docTypeDecide")} kanban-board/minutes`);

    const dialog = screen.getByRole("dialog");
    expect(within(dialog).getAllByText(t("docTypeProposed")).length).toBeGreaterThan(0);
    expect(
      (
        within(dialog).getByRole("radio", {
          name: new RegExp(t("docTypeAgentsOpen")),
        }) as HTMLInputElement
      ).checked,
    ).toBe(true);

    await userEvent.click(within(dialog).getByRole("button", { name: t("docTypeUse") }));

    expect(
      (
        within(dialog).getByRole("radio", {
          name: new RegExp(t("docTypeAgentsClosed")),
        }) as HTMLInputElement
      ).checked,
    ).toBe(true);
    expect(
      (
        within(dialog).getByRole("checkbox", {
          name: new RegExp(t("docTypeAlike")),
        }) as HTMLInputElement
      ).checked,
    ).toBe(false);
  });

  it("offers no way to use a proposal when the plugin proposes nothing", async () => {
    await shown(told([row({ proposed: {} })]));
    await opened(`${t("docTypeDecide")} kanban-board/minutes`);
    expect(screen.queryByRole("button", { name: t("docTypeUse") })).toBeNull();
  });

  it("saves all five axes whole through document_type_decide", async () => {
    await shown(told([row({})]));
    await opened(`${t("docTypeDecide")} kanban-board/minutes`);
    const dialog = screen.getByRole("dialog");

    await userEvent.click(
      within(dialog).getByRole("radio", { name: new RegExp(t("docTypeAgentsClosed")) }),
    );
    await userEvent.click(
      within(dialog).getByRole("radio", { name: new RegExp(t("docTypeShareNever")) }),
    );
    await userEvent.click(
      within(dialog).getByRole("radio", { name: new RegExp(t("docTypePluginsOwn")) }),
    );
    await userEvent.click(
      within(dialog).getByRole("checkbox", { name: new RegExp(t("docTypeAlike")) }),
    );
    await userEvent.click(
      within(dialog).getByRole("radio", { name: new RegExp(t("docTypeNotesNo")) }),
    );
    await userEvent.click(within(dialog).getByRole("button", { name: t("docTypeKeep") }));

    await waitFor(() =>
      expect(asked("document_type_decide")).toEqual([
        {
          cmd: "document_type_decide",
          args: {
            kind: "kanban-board/minutes",
            decided: {
              agents: "closed",
              share: "never",
              plugins: "own",
              indices: ["brain", "review", "forgotten"],
              notes: false,
            },
          },
        },
      ]),
    );
  });

  it("writes nothing when the person cancels", async () => {
    await shown(told([row({})]));
    await opened(`${t("docTypeDecide")} kanban-board/minutes`);

    await userEvent.click(screen.getByRole("button", { name: t("cancel") }));

    expect(asked("document_type_decide")).toEqual([]);
  });

  it("shows the plugin's title with the kind in small type under it", async () => {
    await shown(told([row({ title: "Minutes" })]));

    expect(screen.getByText("Minutes")).toBeTruthy();
    expect(screen.getByText("kanban-board/minutes")).toBeTruthy();
  });

  it("shows only the kind when the type has no title", async () => {
    await shown(told([row({})]));

    expect(screen.getByText("kanban-board/minutes")).toBeTruthy();
    expect(screen.queryByText("Minutes")).toBeNull();
  });

  it("takes the title of the spoken language over the English one and the manifest's", async () => {
    adopt("es");
    await shown(told([row({ title: "Minutes", titles: { en: "Minutes EN", es: "Actas" } })]));

    expect(screen.getByText("Actas")).toBeTruthy();
    expect(screen.queryByText("Minutes EN")).toBeNull();
    expect(screen.queryByText("Minutes")).toBeNull();
  });

  it("still shows the true kind under a title that poses as another type", async () => {
    for (const posing of ["kanban-board/board", "Diario"]) {
      const { unmount } = render(<span />);
      unmount();
      await shown(told([row({ title: posing })]));

      expect(screen.getByText(posing)).toBeTruthy();
      expect(screen.getByText("kanban-board/minutes")).toBeTruthy();
      document.body.innerHTML = "";
    }
  });

  it("shows the same title and kind in the dialog and names the button with both", async () => {
    await shown(told([row({ title: "Minutes" })]));
    const name = `${t("docTypeDecide")} Minutes (kanban-board/minutes)`;

    await opened(name);

    const dialog = screen.getByRole("dialog");
    expect(within(dialog).getByText("Minutes")).toBeTruthy();
    expect(within(dialog).getByText("kanban-board/minutes")).toBeTruthy();
  });
});
