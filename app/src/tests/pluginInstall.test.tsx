import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Asked, Card, Places } from "../api/pluginKeeping";
import { adopt, fill, t } from "../locales";
import PluginInstall from "../ui/PluginInstall";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  answer: (_cmd: string): Promise<unknown> => Promise.resolve("shelf"),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return ipc.answer(cmd);
  },
}));

const asking = (id: string, over: Partial<Asked> = {}): Asked => {
  const made: Omit<Asked, "key"> = {
    id,
    required: true,
    class: "minimal",
    changesTisty: false,
    reach: "everything",
    chosen: null,
    within: null,
    why: null,
    ...over,
  };
  return { key: `${made.id} ${JSON.stringify(made.reach)}`, ...made };
};

const places: Places = {
  lists: [
    { id: "L1", name: "Work" },
    { id: "L2", name: "inbox" },
  ],
  folders: [{ id: "F1", name: "Notes" }],
};

const card = (over: Partial<Card> = {}): Card => ({
  kind: "card",
  print: "abc123",
  id: "acme.tidy",
  name: "Tidy Helper",
  version: "1.2.0",
  description: "Tidies the board.",
  author: "Ana Rojas",
  provenance: "loose",
  official: false,
  required: [
    asking("tasks.read"),
    asking("tasks.write", { chosen: "list", reach: { list: "Inbox" } }),
  ],
  optional: [
    asking("processes.run", { required: false, class: "critical" }),
    asking("docs.write", {
      required: false,
      class: "medium",
      chosen: "folder",
      reach: { folder: "Notes" },
    }),
  ],
  withheld: [asking("sync.run", { required: false })],
  waiting: [],
  warnedRequired: null,
  linked: [],
  documents: [],
  ...over,
});

const installs = () => ipc.calls.filter((one) => one.cmd === "plugin_install");

const mount = (one: Card = card(), onClose = vi.fn(), onInstalled = vi.fn()) => {
  render(<PluginInstall card={one} places={places} onClose={onClose} onInstalled={onInstalled} />);
  return { onClose, onInstalled };
};

const installButton = () => screen.getByRole("button", { name: t("pluginInstallGo") });
const lastWarning = () => screen.findByRole("dialog", { name: t("sureTitle") });

const goesOn = async () => {
  await userEvent.click(installButton());
  const asked = within(await lastWarning());
  await userEvent.click(asked.getByRole("button", { name: t("pluginInstallAnyway") }));
};

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
  ipc.answer = () => Promise.resolve("acme.tidy");
});

describe("the install dialog", () => {
  it("names the plugin, its version and what it asks for", () => {
    mount();

    expect(screen.getByRole("dialog", { name: "Install Tidy Helper" })).toBeTruthy();
    expect(screen.getByText("Version 1.2.0 · acme.tidy")).toBeTruthy();
    expect(screen.getByText(t("pluginUnverified"))).toBeTruthy();
    expect(screen.queryByText(/Ana Rojas/)).toBeNull();
    expect(screen.getByText("Read your tasks")).toBeTruthy();
    expect(screen.getByText("Run programs on this computer")).toBeTruthy();
    expect(screen.getByText("Start a sync")).toBeTruthy();
    expect(screen.getByText(t("pluginWithheld"))).toBeTruthy();
  });

  it("lists the files outside Tisty it may ask to reach, and says each is asked later", () => {
    const { container } = render(
      <PluginInstall
        card={card({ linked: ["{home}/.claude/skills/**", "{home}/.claude/CLAUDE.md"] })}
        places={places}
        onClose={() => {}}
        onInstalled={() => {}}
      />,
    );

    expect(screen.getByText(t("pluginLinked"))).toBeTruthy();
    expect(screen.getByText(t("pluginLinkedAsked"))).toBeTruthy();
    const items = [...container.querySelectorAll("ul[data-linked] li")];
    expect(items.map((one) => one.textContent)).toEqual([
      "{home}/.claude/skills/**",
      "{home}/.claude/CLAUDE.md",
    ]);
  });

  it("shows nothing about outside files when the plugin names none", () => {
    const { container } = render(
      <PluginInstall card={card()} places={places} onClose={() => {}} onInstalled={() => {}} />,
    );

    expect(screen.queryByText(t("pluginLinked"))).toBeNull();
    expect(screen.queryByText(t("pluginLinkedAsked"))).toBeNull();
    expect(container.querySelector("[data-linked]")).toBeNull();
  });

  it("tells each type of document it declares and what it holds agents to", () => {
    const { container } = render(
      <PluginInstall
        card={card({
          documents: [
            { kind: "acme/minutes", madeBy: "person", agents: "add", attach: false },
            { kind: "acme/board", madeBy: "plugin", agents: "nothing", attach: false },
            { kind: "acme/draft", madeBy: "agents", agents: "write", attach: true },
          ],
        })}
        places={places}
        onClose={() => {}}
        onInstalled={() => {}}
      />,
    );

    expect(screen.getByText(t("pluginDocuments"))).toBeTruthy();
    expect(screen.getByText(t("pluginDocumentsWhy"))).toBeTruthy();
    const said = [...container.ownerDocument.querySelectorAll("ul[data-documents] li")];
    expect(said.map((one) => one.textContent)).toEqual([
      `acme/minutes${t("pluginDocAdd")} ${t("pluginDocNoFiles")} ${t("pluginDocByYou")}`,
      `acme/board${t("pluginDocNothing")} ${t("pluginDocByPlugin")}`,
      `acme/draft${t("pluginDocWrite")}`,
    ]);
  });

  it("says nothing about documents when the plugin declares no type", () => {
    mount();

    expect(screen.queryByText(t("pluginDocuments"))).toBeNull();
    expect(screen.queryByText(t("pluginDocumentsWhy"))).toBeNull();
  });

  it("preselects the list the plugin suggested, ignoring case", () => {
    mount();

    const [list] = screen.getAllByRole("combobox") as HTMLSelectElement[];
    expect(list.value).toBe("L2");
  });

  it("shows the description as text, not as markup", () => {
    const { container } = render(
      <PluginInstall
        card={card({ description: "Does <b>bold</b> things" })}
        places={places}
        onClose={() => {}}
        onInstalled={() => {}}
      />,
    );

    expect(screen.getByText("Does <b>bold</b> things")).toBeTruthy();
    expect(container.querySelector("b")).toBeNull();
    expect(document.querySelector("b")).toBeNull();
  });

  it("shows the why of each permission as its author's words, after the line that says so", () => {
    mount(
      card({
        required: [asking("tasks.read", { why: "To show your board." })],
        optional: [asking("docs.write", { required: false, why: "To save notes." })],
        withheld: [],
      }),
    );

    const whys = [...document.querySelectorAll("[data-why]")];
    expect(whys.map((one) => one.textContent)).toEqual([
      `${t("pluginWhySaid")} To show your board.`,
      `${t("pluginWhySaid")} To save notes.`,
    ]);
    expect(whys.every((one) => one.querySelector("q"))).toBe(true);
  });

  it("shows markup in a why as plain text and makes no element from it", () => {
    mount(
      card({
        required: [asking("tasks.read", { why: "<b>x</b> **x** {{name}}" })],
        optional: [],
        withheld: [],
      }),
    );

    expect(document.querySelector("q")?.textContent).toBe("<b>x</b> **x** {{name}}");
    expect(document.querySelector("q b")).toBeNull();
    expect(document.querySelector("b")).toBeNull();
    expect(document.querySelector("q strong")).toBeNull();
  });

  it("says why, its name and what it does in the language Tisty speaks, else in English, else as the manifest", () => {
    const whys = { en: "To show your board, in English.", es: "Para mostrar tu tablero." };
    const one = card({
      required: [asking("tasks.read", { why: "To show your board.", whys })],
      optional: [asking("docs.write", { required: false, why: "To save notes." })],
      locales: { en: { name: "Tidy" }, es: { name: "Orden", description: "Ordena el tablero." } },
    });
    const seen = (tongue: string) => {
      adopt(tongue);
      const { unmount } = render(
        <PluginInstall card={one} places={places} onClose={vi.fn()} onInstalled={vi.fn()} />,
      );
      const said = [...document.querySelectorAll("[data-why] q")].map((it) => it.textContent);
      const titled = screen.queryByText(fill("pluginInstallTitle", NAMES[tongue]));
      const does = screen.queryByText(tongue === "es" ? "Ordena el tablero." : "Tidies the board.");
      const found = [titled !== null, does !== null];
      unmount();
      return [...said, ...found];
    };
    const NAMES: Record<string, string> = { es: "Orden", fr: "Tidy" };

    expect(seen("es")).toEqual(["Para mostrar tu tablero.", "To save notes.", true, true]);
    expect(seen("fr")).toEqual(["To show your board, in English.", "To save notes.", true, true]);
  });

  it("draws no why when the permission has none", () => {
    mount(card());

    expect(document.querySelector("[data-why]")).toBeNull();
    expect(screen.queryByText(t("pluginWhySaid"))).toBeNull();
  });

  it("says when it needs no permissions and offers no way to choose", () => {
    mount(card({ required: [], optional: [], withheld: [] }));

    expect(screen.getByText(t("pluginAsksNothing"))).toBeTruthy();
    expect(screen.queryByRole("button", { name: t("pluginMarkAll") })).toBeNull();
    expect(installButton().hasAttribute("disabled")).toBe(false);
  });

  const box = (name: string) => screen.getByRole("checkbox", { name }) as HTMLInputElement;
  const every = () => userEvent.click(screen.getByRole("button", { name: t("pluginMarkAll") }));
  const RUNS = "Run programs on this computer";
  const accepts = () => box(fill("pluginWarnAccept", RUNS));
  const blocked = () => installButton().hasAttribute("disabled");

  it("lists the needed ones with nothing to tick, and the others unmarked, each with its why", () => {
    mount(
      card({
        optional: [
          asking("processes.run", { required: false, class: "critical", why: "To build." }),
        ],
      }),
    );

    expect(screen.getByText(t("pluginAsksRequiredWhy"))).toBeTruthy();
    expect(screen.queryByRole("checkbox", { name: "Read your tasks" })).toBeNull();
    expect(box(RUNS).checked).toBe(false);
    expect(box(RUNS).disabled).toBe(false);
    expect(document.querySelector("[data-why] q")?.textContent).toBe("To build.");
    expect(blocked()).toBe(false);
  });

  it("asks to accept a risky one on its own, also when they take every one", async () => {
    mount();
    expect(screen.queryByRole("alert")).toBeNull();

    await every();

    expect(screen.getByRole("alert").textContent).toContain(t("pluginWarnCritical"));
    expect(screen.getByRole("alert").closest("[data-permission]")?.textContent).toContain(RUNS);
    expect(box(RUNS).checked).toBe(true);
    expect(blocked()).toBe(true);
    await userEvent.click(accepts());
    expect(blocked()).toBe(false);
  });

  it("starts with every box empty, and takes them all back when asked again", async () => {
    mount();
    const NOTES = "Create and change your documents";
    expect([box(RUNS).checked, box(NOTES).checked]).toEqual([false, false]);

    await every();
    expect([box(RUNS).checked, box(NOTES).checked]).toEqual([true, true]);
    await userEvent.click(accepts());
    await userEvent.click(screen.getByRole("button", { name: t("pluginMarkNone") }));

    expect([box(RUNS).checked, box(NOTES).checked]).toEqual([false, false]);
    await every();
    expect(accepts().checked).toBe(false);
  });

  it("keeps the basic ones it needs in one row that names them, closed and able to take the focus", async () => {
    mount(
      card({
        required: [
          asking("tasks.read", { why: "To count them." }),
          asking("events.hear", { reach: { event: "tasks" } }),
          asking("tasks.write", { chosen: "list", reach: { list: "Elsewhere" } }),
          asking("docs.write", { class: "medium" }),
        ],
        optional: [asking("docs.read", { required: false })],
      }),
    );

    const row = document.querySelector("details[data-basics]") as HTMLDetailsElement;
    const names = [...row.querySelectorAll("li")].map((one) => one.dataset.permission);
    expect(names).toEqual(["tasks.read", "events.hear"]);
    expect(row.querySelector("summary")?.textContent).toContain(`(${t("pluginHearTasks")})`);
    expect(row.querySelector("summary")?.textContent).toContain("Read your tasks");
    expect(row.querySelector("summary")?.textContent).toContain(fill("pluginBasics", "2"));
    expect(row.open).toBe(false);
    row.querySelector("summary")?.focus();
    expect(document.activeElement).toBe(row.querySelector("summary"));
  });

  it("leaves a basic one that comes alone as any other", () => {
    mount();

    expect(document.querySelector("[data-basics]")).toBeNull();
  });

  it("says beside the buttons what is still to do, and opens at its title", async () => {
    mount(
      card({
        required: [asking("tasks.write", { chosen: "list", reach: { list: "Elsewhere" } })],
      }),
    );
    const said = () => screen.getByRole("status").textContent;
    expect(document.activeElement?.tagName).toBe("H2");
    expect(said()).toBe(fill("pluginMissingPlace", "Create and change your tasks"));

    await userEvent.click(box(RUNS));
    expect(said()).toBe(fill("pluginMissingRead", RUNS));

    await userEvent.click(accepts());
    await userEvent.selectOptions(screen.getAllByRole("combobox")[0], "L1");
    expect(said()).toBe("");
    expect(blocked()).toBe(false);
  });

  it("forgets what was accepted once the permission is unmarked", async () => {
    mount();
    await userEvent.click(box(RUNS));
    await userEvent.click(accepts());
    await userEvent.click(box(RUNS));
    expect(screen.queryByRole("alert")).toBeNull();
    expect(blocked()).toBe(false);

    await userEvent.click(box(RUNS));
    expect(accepts().checked).toBe(false);
    expect(blocked()).toBe(true);
  });

  it("installs with the needed ones and only the places of what it takes", async () => {
    const { onInstalled } = mount();

    await goesOn();

    await waitFor(() => expect(onInstalled).toHaveBeenCalledWith("Tidy Helper"));
    expect(installs()).toEqual([
      {
        cmd: "plugin_install",
        args: {
          print: "abc123",
          marked: {
            taken: [],
            accepted: [],
            within: { 'tasks.write {"list":"Inbox"}': "L2" },
            unverified: true,
          },
        },
      },
    ]);
  });

  it("installs with just the one marked", async () => {
    mount();
    await userEvent.click(box(RUNS));
    await userEvent.click(accepts());
    await goesOn();

    await waitFor(() => expect(installs()).toHaveLength(1));
    const run = 'processes.run "everything"';
    expect(installs()[0].args.marked).toEqual({
      taken: [run],
      accepted: [run],
      within: { 'tasks.write {"list":"Inbox"}': "L2" },
      unverified: true,
    });
  });

  it("installs with every permission once each risky one was accepted", async () => {
    const { onInstalled } = mount();
    await every();
    await userEvent.click(accepts());

    await goesOn();

    await waitFor(() => expect(onInstalled).toHaveBeenCalled());
    const run = 'processes.run "everything"';
    expect(installs()[0].args.marked).toEqual({
      taken: [run, 'docs.write {"folder":"Notes"}'],
      accepted: [run],
      within: { 'tasks.write {"list":"Inbox"}': "L2", 'docs.write {"folder":"Notes"}': "F1" },
      unverified: true,
    });
  });

  it("says apart what Tisty does not do yet, and gives none of it", async () => {
    mount(card({ optional: [], waiting: [asking("docs.write", { required: false })] }));
    const said = screen.getByText(t("pluginWaiting"));
    expect(said.nextElementSibling?.textContent).toContain("Create and change your documents");
    expect(screen.queryByRole("checkbox", { name: "Create and change your documents" })).toBeNull();
    await goesOn();
    await waitFor(() => expect(installs()).toHaveLength(1));
    expect(installs()[0].args.marked).toMatchObject({ taken: [], accepted: [] });
  });

  it("asks to accept each risky one it cannot work without, under it", async () => {
    const net = asking("network.fetch", { class: "risky", reach: { hosts: ["a.com"] } });
    mount(
      card({
        required: [net],
        optional: [],
        warnedRequired: { class: "risky", ids: ["network.fetch"] },
      }),
    );
    expect(blocked()).toBe(true);
    expect(screen.getByRole("alert").closest("[data-permission]")).toBeTruthy();
    await userEvent.click(box(fill("pluginWarnAccept", "Connect to the internet")));
    await goesOn();
    await waitFor(() => expect(installs()).toHaveLength(1));
    expect(installs()[0].args.marked).toMatchObject({ taken: [], accepted: [net.key] });
  });

  it("will not install until a place is chosen for what had no match", async () => {
    mount(
      card({
        required: [asking("tasks.write", { chosen: "list", reach: { list: "Elsewhere" } })],
        optional: [],
      }),
    );

    expect(installButton().hasAttribute("disabled")).toBe(true);

    await userEvent.selectOptions(screen.getByRole("combobox"), "L1");
    expect(installButton().hasAttribute("disabled")).toBe(false);
    await goesOn();

    await waitFor(() => expect(installs()).toHaveLength(1));
    expect((installs()[0].args.marked as { within: unknown }).within).toEqual({
      'tasks.write {"list":"Elsewhere"}': "L1",
    });
  });

  it("says in English that the package changed and stops installing until it is chosen again", async () => {
    ipc.answer = () => Promise.reject({ code: "lookAgain" });
    const { onInstalled, onClose } = mount();

    await goesOn();

    expect((await screen.findByRole("alert")).textContent).toBe(t("pluginNoLookAgain"));
    expect(t("pluginNoLookAgain")).toBe("The package changed since you chose it. Choose it again.");
    expect(onInstalled).not.toHaveBeenCalled();
    expect(onClose).not.toHaveBeenCalled();
    await waitFor(() => expect(installButton().hasAttribute("disabled")).toBe(true));
  });

  it("says it in Spanish when the language is Spanish", async () => {
    adopt("es");
    ipc.answer = () => Promise.reject({ code: "lookAgain" });
    mount();

    await goesOn();

    expect((await screen.findByRole("alert")).textContent).toBe(
      "El paquete cambió desde que lo elegiste. Elígelo de nuevo.",
    );
    expect(fill("pluginInstallTitle", "Tidy Helper")).toBe("Instalar Tidy Helper");
  });

  it("asks a last time before one nobody reviewed comes in, with going back as the main answer", async () => {
    mount(card({ required: [], optional: [] }));
    await userEvent.click(installButton());

    const asked = await lastWarning();
    expect(asked.textContent).toContain("Install it only if you trust its author.");
    const back = within(asked).getByRole("button", { name: t("cancel") });
    await waitFor(() => expect(document.activeElement).toBe(back));
    await userEvent.keyboard("{Enter}");

    expect(screen.queryByRole("dialog", { name: t("sureTitle") })).toBeNull();
    expect(screen.getByRole("dialog", { name: "Install Tidy Helper" })).toBeTruthy();
    expect(installs()).toEqual([]);
  });

  it("shows a signed one its risks once and takes them all together, with no last warning", async () => {
    const net = asking("network.fetch", { class: "risky", reach: { hosts: ["a.com"] } });
    const run = asking("processes.run", { class: "critical" });
    mount(
      card({
        provenance: "listed",
        required: [net, run],
        optional: [],
        withheld: [],
        warnedRequired: { class: "critical", ids: ["network.fetch", "processes.run"] },
      }),
    );

    expect(screen.getByText(t("pluginSigned"))).toBeTruthy();
    expect(screen.getByText("Version 1.2.0 · By Ana Rojas · acme.tidy")).toBeTruthy();
    expect(screen.queryByRole("checkbox")).toBeNull();
    expect(screen.getByRole("status").textContent).toBe(t("pluginInstallGives"));
    await userEvent.click(screen.getByRole("button", { name: t("pluginInstallGive") }));

    await waitFor(() => expect(installs()).toHaveLength(1));
    expect(screen.queryByRole("dialog", { name: t("sureTitle") })).toBeNull();
    expect(installs()[0].args.marked).toEqual({
      taken: [],
      accepted: [net.key, run.key],
      within: {},
      unverified: false,
    });
  });

  it("links Tisty's terms once in each dialog that warns, and nowhere else", async () => {
    const terms = () => screen.queryAllByRole("button", { name: new RegExp(t("pluginTerms")) });
    const { unmount } = render(
      <PluginInstall
        card={card({ optional: [] })}
        places={places}
        onClose={vi.fn()}
        onInstalled={vi.fn()}
      />,
    );
    expect(terms()).toHaveLength(0);
    unmount();

    mount(card({ required: [asking("processes.run", { class: "critical" })], optional: [] }));
    expect(terms()).toHaveLength(1);
    await userEvent.click(accepts());
    await userEvent.click(installButton());
    const asked = within(await lastWarning());
    expect(asked.getAllByRole("button", { name: new RegExp(t("pluginTerms")) })).toHaveLength(1);
  });

  it("closes without sending anything on Cancel", async () => {
    const { onClose } = mount();

    await userEvent.click(screen.getByRole("button", { name: t("cancel") }));

    expect(onClose).toHaveBeenCalledTimes(1);
    expect(ipc.calls).toEqual([]);
  });
});
