import { render, screen, waitFor } from "@testing-library/react";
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
  withheld: [asking("sync.round", { required: false })],
  warnedAll: { class: "critical", ids: ["processes.run"] },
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
    expect(screen.getByText(t("pluginFromLoose"))).toBeTruthy();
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
        warnedAll: null,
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
        warnedAll: null,
      }),
    );

    expect(document.querySelector("q")?.textContent).toBe("<b>x</b> **x** {{name}}");
    expect(document.querySelector("q b")).toBeNull();
    expect(document.querySelector("b")).toBeNull();
    expect(document.querySelector("q strong")).toBeNull();
  });

  it("draws no why when the permission has none", () => {
    mount(card());

    expect(document.querySelector("[data-why]")).toBeNull();
    expect(screen.queryByText(t("pluginWhySaid"))).toBeNull();
  });

  it("says when it needs no permissions and offers no way to choose", () => {
    mount(card({ required: [], optional: [], withheld: [], warnedAll: null }));

    expect(screen.getByText(t("pluginAsksNothing"))).toBeTruthy();
    expect(screen.queryByRole("radio")).toBeNull();
    expect(installButton().hasAttribute("disabled")).toBe(false);
  });

  it("warns only after choosing every permission, and asks to tick before it installs", async () => {
    mount();

    expect(screen.queryByRole("alert")).toBeNull();
    expect(installButton().hasAttribute("disabled")).toBe(false);

    await userEvent.click(screen.getByRole("radio", { name: t("pluginWayAll") }));

    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(t("pluginWarnTitleCritical"));
    expect(alert.textContent).toContain("Run programs on this computer");
    expect(installButton().hasAttribute("disabled")).toBe(true);

    await userEvent.click(screen.getByRole("checkbox", { name: t("pluginWarnRead") }));
    expect(installButton().hasAttribute("disabled")).toBe(false);
  });

  it("unticks the box when the way goes back to the needed ones", async () => {
    mount();
    await userEvent.click(screen.getByRole("radio", { name: t("pluginWayAll") }));
    await userEvent.click(screen.getByRole("checkbox", { name: t("pluginWarnRead") }));

    await userEvent.click(screen.getByRole("radio", { name: t("pluginWayRequired") }));
    expect(screen.queryByRole("alert")).toBeNull();

    await userEvent.click(screen.getByRole("radio", { name: t("pluginWayAll") }));
    const box = screen.getByRole("checkbox", { name: t("pluginWarnRead") }) as HTMLInputElement;
    expect(box.checked).toBe(false);
    expect(installButton().hasAttribute("disabled")).toBe(true);
  });

  it("installs with the needed ones and only the places of what it takes", async () => {
    const { onInstalled } = mount();

    await userEvent.click(installButton());

    await waitFor(() => expect(onInstalled).toHaveBeenCalledWith("Tidy Helper"));
    expect(installs()).toEqual([
      {
        cmd: "plugin_install",
        args: {
          print: "abc123",
          path: "required",
          warningRead: false,
          within: { 'tasks.write {"list":"Inbox"}': "L2" },
        },
      },
    ]);
  });

  it("installs with every permission once the warning was read, with the places of all of them", async () => {
    const { onInstalled } = mount();
    await userEvent.click(screen.getByRole("radio", { name: t("pluginWayAll") }));
    await userEvent.click(screen.getByRole("checkbox", { name: t("pluginWarnRead") }));

    await userEvent.click(installButton());

    await waitFor(() => expect(onInstalled).toHaveBeenCalled());
    expect(installs()[0].args).toEqual({
      print: "abc123",
      path: "all",
      warningRead: true,
      within: { 'tasks.write {"list":"Inbox"}': "L2", 'docs.write {"folder":"Notes"}': "F1" },
    });
  });

  it("will not install until a place is chosen for what had no match", async () => {
    mount(
      card({
        required: [asking("tasks.write", { chosen: "list", reach: { list: "Elsewhere" } })],
        optional: [],
        warnedAll: null,
      }),
    );

    expect(installButton().hasAttribute("disabled")).toBe(true);

    await userEvent.selectOptions(screen.getByRole("combobox"), "L1");
    expect(installButton().hasAttribute("disabled")).toBe(false);
    await userEvent.click(installButton());

    await waitFor(() => expect(installs()).toHaveLength(1));
    expect(installs()[0].args.within).toEqual({ 'tasks.write {"list":"Elsewhere"}': "L1" });
  });

  it("says in English that the package changed and stops installing until it is chosen again", async () => {
    ipc.answer = () => Promise.reject({ code: "lookAgain" });
    const { onInstalled, onClose } = mount();

    await userEvent.click(installButton());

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

    await userEvent.click(screen.getByRole("button", { name: t("pluginInstallGo") }));

    expect((await screen.findByRole("alert")).textContent).toBe(
      "El paquete cambió desde que lo elegiste. Elígelo de nuevo.",
    );
    expect(fill("pluginInstallTitle", "Tidy Helper")).toBe("Instalar Tidy Helper");
  });

  it("closes without sending anything on Don't install", async () => {
    const { onClose } = mount();

    await userEvent.click(screen.getByRole("button", { name: t("pluginDontInstall") }));

    expect(onClose).toHaveBeenCalledTimes(1);
    expect(ipc.calls).toEqual([]);
  });
});
