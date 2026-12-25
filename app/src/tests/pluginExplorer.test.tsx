import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Card, Looked, Shelf, Shelved } from "../api/pluginKeeping";
import { adopt, fill, t, type Word } from "../locales";
import { refusedAs } from "../plugins/keeping";
import PluginExplorer from "../ui/PluginExplorer";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  open: null as unknown,
  refresh: null as unknown,
  refusal: null as unknown,
  install: null as unknown,
  about: null as string | null,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "directory_open") return Promise.resolve(ipc.open);
    if (cmd === "directory_refresh") {
      return ipc.refusal ? Promise.reject(ipc.refusal) : Promise.resolve(ipc.refresh);
    }
    if (cmd === "directory_about") return Promise.resolve(ipc.about);
    if (cmd === "directory_install" || cmd === "plugin_look_own")
      return Promise.resolve(ipc.install);
    return Promise.resolve(null);
  },
}));

const entry = (over: Partial<Shelved> = {}): Shelved => ({
  id: "kanban-board",
  name: "Kanban Board",
  version: "1.0.0",
  description: "Columns for your tasks",
  on: "2026-12-10",
  author: "Ana Rojas",
  categories: ["planning"],
  keywords: ["boards", "Productividad"],
  also: [],
  official: false,
  carried: false,
  permissions: [
    { id: "store.own", required: true, class: "minimal" },
    { id: "docs.read", required: false, class: "medium" },
  ],
  installed: null,
  another: null,
  opens: true,
  newest: null,
  ...over,
});

const shelf = (
  entries: Shelved[],
  standing: Shelf["standing"] = "ready",
  community = true,
): Shelf => ({
  standing,
  community,
  issued: 5,
  entries,
});

const card = { kind: "card", id: "kanban-board", name: "Kanban Board" } as unknown as Card;

const called = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const mount = async (opened: Shelf) => {
  ipc.open = opened;
  const onCard = vi.fn();
  const onClose = vi.fn();
  const onPaused = vi.fn();
  render(<PluginExplorer onCard={onCard} onClose={onClose} onPaused={onPaused} />);
  await waitFor(() => expect(called("directory_open")).toHaveLength(1));
  return { onCard, onClose, onPaused };
};

const choose = async (name: string) => {
  await userEvent.click(await screen.findByText(name));
};

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
  ipc.refresh = null;
  ipc.refusal = null;
  ipc.install = null;
  ipc.about = null;
});

describe("The plugin explorer", () => {
  it("lists each entry with who makes it and marks what is installed", async () => {
    await mount(
      shelf([
        entry({ installed: "0.9.0" }),
        entry({ id: "mood", name: "Mood", author: "Leo Paz" }),
      ]),
    );

    expect(await screen.findByText("Kanban Board")).toBeTruthy();
    expect(screen.getByText(fill("pluginBy", "Leo Paz"))).toBeTruthy();
    expect(screen.getByText(fill("explorerInstalledAt", "0.9.0"))).toBeTruthy();
    expect(screen.getAllByText(/^Installed/)).toHaveLength(1);
    expect(screen.getByText("Mood")).toBeTruthy();
  });

  it("filters the list as the person searches", async () => {
    await mount(shelf([entry(), entry({ id: "mood", name: "Mood" })]));
    await screen.findByText("Mood");

    await userEvent.type(screen.getByRole("searchbox"), "mood");

    expect(screen.queryByText("Kanban Board")).toBeNull();
    expect(screen.getByText("Mood")).toBeTruthy();
  });

  it("holds the list to one category and puts it in another order, from one button", async () => {
    await mount(
      shelf([
        entry(),
        entry({ id: "mood", name: "Mood", categories: ["personal"], on: "2026-12-20" }),
        entry({ id: "atlas", name: "Atlas", categories: [], on: "2026-12-15" }),
      ]),
    );
    const names = () =>
      Array.from(document.querySelectorAll("[data-entry]"), (one) =>
        one.getAttribute("data-entry"),
      );
    const sift = (category: Word, order: Word) =>
      screen.getByRole("button", { name: fill("pluginsSiftNamed", t(category), t(order)) });
    await screen.findByText("Mood");
    expect(names()).toEqual(["atlas", "kanban-board", "mood"]);

    await userEvent.click(sift("pluginsEveryCategory", "pluginsByName"));
    expect(screen.queryByRole("menuitem", { name: t("pluginCategoryWriting") })).toBeNull();
    await userEvent.click(screen.getByRole("menuitem", { name: t("pluginsByRecent") }));
    expect(names()).toEqual(["mood", "atlas", "kanban-board"]);

    await userEvent.click(sift("pluginsEveryCategory", "pluginsByRecent"));
    await userEvent.click(screen.getByRole("menuitem", { name: t("pluginCategoryPersonal") }));
    expect(names()).toEqual(["mood"]);
    expect(sift("pluginCategoryPersonal", "pluginsByRecent")).toBeTruthy();
  });

  it("shows what one says at length as plain text, and finds others by a keyword of it", async () => {
    ipc.about = "First line.\n<b>Not bold</b> [link](https://example.com)";
    await mount(shelf([entry(), entry({ id: "mood", name: "Mood", keywords: ["feelings"] })]));

    await choose("Kanban Board");
    const about = await waitFor(() => {
      const found = document.querySelector("[data-about]");
      expect(found).toBeTruthy();
      return found as HTMLElement;
    });
    expect(about.textContent).toBe(ipc.about);
    expect(about.children).toHaveLength(0);
    expect(called("directory_about")[0].args).toEqual({ id: "kanban-board" });

    await userEvent.click(
      screen.getByRole("button", { name: fill("explorerFindKeyword", "boards") }),
    );
    expect((screen.getByRole("searchbox") as HTMLInputElement).value).toBe("boards");
    expect(screen.getByText("Kanban Board")).toBeTruthy();
    expect(screen.queryByText("Mood")).toBeNull();
  });

  it("offers Tisty's own before there is any directory, installed from the copy that came with it", async () => {
    ipc.install = card;
    const own = entry({
      id: "ideas",
      name: "Ideas",
      keywords: [],
      on: null,
      official: true,
      carried: true,
    });
    const { onCard } = await mount(shelf([own], "noDirectory"));

    expect(await screen.findByText(t("pluginOfficial"))).toBeTruthy();
    expect(screen.getByRole("searchbox").hasAttribute("disabled")).toBe(false);
    await choose("Ideas");
    await userEvent.click(screen.getByRole("button", { name: t("pluginInstallGo") }));

    await waitFor(() => expect(onCard).toHaveBeenCalledWith(card));
    expect(called("plugin_look_own")[0].args).toEqual({ id: "ideas" });
    expect(called("directory_install")).toEqual([]);
  });

  it("brings one of Tisty's own from the directory when the newer one is there, with the community off", async () => {
    ipc.install = card;
    const own = entry({ id: "ideas", name: "Ideas", keywords: [], official: true });
    const { onCard } = await mount(shelf([own], "ready", false));

    expect(await screen.findByText(t("pluginOfficial"))).toBeTruthy();
    await choose("Ideas");
    await userEvent.click(screen.getByRole("button", { name: t("pluginInstallGo") }));

    await waitFor(() => expect(onCard).toHaveBeenCalledWith(card));
    expect(called("directory_install")[0].args).toEqual({ id: "ideas" });
    expect(called("plugin_look_own")).toEqual([]);
  });

  it("marks Tisty's own apart from the rest of the directory, in the list and once chosen", async () => {
    const own = entry({ id: "ideas", name: "Ideas", official: true });
    await mount(shelf([own, entry()]));

    expect(await screen.findAllByText(t("pluginOfficial"))).toHaveLength(1);
    expect(screen.getAllByText(t("pluginVerified"))).toHaveLength(1);
    await choose("Kanban Board");
    expect(screen.getByText(t("pluginVerified")).title).toBe(t("pluginVerifiedWhy"));
    expect(screen.queryByText(t("pluginOfficial"))).toBeNull();
  });

  it("says on each card whether it is there or can be installed, and nothing on one that cannot", async () => {
    const newest = { version: "1.0.0", code: "apiAhead", about: "2.0.0" };
    await mount(
      shelf([
        entry(),
        entry({ id: "mood", name: "Mood", installed: "0.9.0" }),
        entry({ id: "ahead", name: "Ahead", opens: false, newest }),
      ]),
    );

    await screen.findByText("Kanban Board");
    const card = (id: string) =>
      within(document.querySelector<HTMLElement>(`[data-entry="${id}"]`) as HTMLElement);
    expect(card("kanban-board").getByText(t("pluginInstallGo"))).toBeTruthy();
    expect(card("mood").getByText(fill("explorerInstalledAt", "0.9.0"))).toBeTruthy();
    expect(card("mood").queryByText(t("pluginInstallGo"))).toBeNull();
    expect(card("ahead").queryByText(t("pluginInstallGo"))).toBeNull();
    await choose("Kanban Board");
    expect(screen.getByRole("button", { name: t("pluginInstallGo") })).toBeTruthy();
    expect(called("directory_install")).toEqual([]);
  });

  it("does not take another with the same id for this one, and says to remove it first", async () => {
    await mount(shelf([entry({ another: "My board" })]));

    const card = (await screen.findByText("Kanban Board")).closest("button") as HTMLElement;
    expect(within(card).queryByText(t("pluginInstallGo"))).toBeNull();
    expect(within(card).queryByText(fill("explorerInstalledAt", "1.0.0"))).toBeNull();
    await choose("Kanban Board");

    expect(screen.getByText(t("explorerAnother"))).toBeTruthy();
    expect(screen.getByText(refusedAs("anotherHere", "My board"))).toBeTruthy();
    const go = screen.getByRole("button", { name: t("pluginInstallGo") }) as HTMLButtonElement;
    expect(go.disabled).toBe(true);
  });

  it("says nothing matches when the search finds nothing", async () => {
    await mount(shelf([entry()]));
    await screen.findByText("Kanban Board");

    await userEvent.type(screen.getByRole("searchbox"), "zzz");

    expect(screen.getByText(t("explorerNone"))).toBeTruthy();
  });

  it("asks for the directory again when told to update it", async () => {
    ipc.refresh = shelf([entry({ id: "fresh", name: "Fresh One" })]);
    await mount(shelf([entry()]));
    await screen.findByText("Kanban Board");

    await userEvent.click(screen.getByRole("button", { name: t("explorerRefresh") }));

    expect(await screen.findByText("Fresh One")).toBeTruthy();
    expect(called("directory_refresh")).toHaveLength(1);
  });

  it.each([
    ["there is none to update yet", "noDirectory", "explorerStillNoDirectory"],
    ["it is up to date", "ready", "explorerRefreshed"],
  ] as const)("answers that %s each time it is told to update it", async (_, standing, word) => {
    ipc.refresh = shelf([], standing);
    await mount(shelf([], standing));
    const button = screen.getByRole("button", { name: t("explorerRefresh") });
    expect(screen.queryByText(t(word))).toBeNull();

    await userEvent.click(button);
    await waitFor(() => expect(screen.getByRole("status").textContent).toBe(t(word)));
    await userEvent.click(button);

    await waitFor(() => expect(screen.getByRole("status").textContent).toBe(t(word)));
    expect(called("directory_refresh")).toHaveLength(2);
  });

  it("names what the update paused, and says so to whoever keeps the list", async () => {
    ipc.refresh = { ...shelf([]), paused: ["Kanban Board", "Mood"] };
    const { onPaused } = await mount(shelf([entry()]));
    expect(onPaused).not.toHaveBeenCalled();

    await userEvent.click(screen.getByRole("button", { name: t("explorerRefresh") }));

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toContain(fill("explorerPaused", "Kanban Board · Mood"));
    expect(alert.textContent).toContain(t("explorerPausedWhy"));
    expect(onPaused).toHaveBeenCalledTimes(1);
  });

  it("takes the answer back when the next update fails", async () => {
    ipc.refresh = shelf([entry()]);
    await mount(shelf([entry()]));
    const button = screen.getByRole("button", { name: t("explorerRefresh") });
    await userEvent.click(button);
    await screen.findByText(t("explorerRefreshed"));
    ipc.refusal = { code: "offline" };

    await userEvent.click(button);

    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(screen.queryByText(t("explorerRefreshed"))).toBeNull();
  });

  it.each([
    ["empty", "explorerEmpty"],
    ["noDirectory", "explorerNoDirectory"],
  ] as const)("shows the text of the %s standing", async (standing, word) => {
    await mount(shelf([], standing));

    expect(await screen.findByText(t(word))).toBeTruthy();
    const renew = screen.getByRole("button", { name: t("explorerRefresh") });
    await waitFor(() => expect(document.activeElement).toBe(renew));
  });

  it("opens in the search when there is a directory to look in", async () => {
    await mount(shelf([entry()]));

    await waitFor(() => expect(document.activeElement).toBe(screen.getByRole("searchbox")));
  });

  it("with the community off, says what to turn on instead of that nothing was found", async () => {
    await mount(shelf([], "ready", false));

    expect(await screen.findByText(t("explorerCommunityOff"))).toBeTruthy();
    expect(screen.queryByText(t("explorerNone"))).toBeNull();
  });

  it("closes with Escape from a chosen entry too, and goes back to the search from it", async () => {
    const { onClose } = await mount(shelf([entry()]));
    await choose("Kanban Board");

    await userEvent.keyboard("{Escape}");
    expect(onClose).toHaveBeenCalledTimes(1);

    await userEvent.click(screen.getByRole("button", { name: new RegExp(t("explorerBack")) }));
    expect(document.activeElement).toBe(screen.getByRole("searchbox"));
  });

  it("shows what a chosen entry asks for, with its class", async () => {
    await mount(shelf([entry()]));

    await choose("Kanban Board");

    expect(screen.getByText(t("pluginCanStoreOwn"))).toBeTruthy();
    expect(screen.getByText(t("pluginCanDocsRead"))).toBeTruthy();
    expect(screen.getByText(t("pluginClassMinimal"))).toBeTruthy();
    expect(screen.getByText(t("pluginClassMedium"))).toBeTruthy();
    expect(screen.getByText(t("pluginRequired"))).toBeTruthy();
  });

  it("installs the chosen entry and hands over the card", async () => {
    ipc.install = card satisfies Looked;
    const { onCard } = await mount(shelf([entry()]));
    await choose("Kanban Board");

    await userEvent.click(screen.getByRole("button", { name: t("pluginInstallGo") }));

    await waitFor(() => expect(onCard).toHaveBeenCalledWith(card));
    expect(called("directory_install")[0].args).toEqual({ id: "kanban-board" });
  });

  it("shows why a download was refused", async () => {
    ipc.install = { kind: "refused", code: "notDelivered", about: null } satisfies Looked;
    const { onCard } = await mount(shelf([entry()]));
    await choose("Kanban Board");

    await userEvent.click(screen.getByRole("button", { name: t("pluginInstallGo") }));

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toBe(t("pluginNoNotDelivered"));
    const go = screen.getByRole("button", { name: t("pluginInstallGo") });
    expect(alert.compareDocumentPosition(go)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    expect(onCard).not.toHaveBeenCalled();
  });

  it.each([
    [
      "missing",
      "license",
      "Its manifest does not say license, and every plugin has to. It does not install.",
    ],
    ["license", "Zlib", "It is, or brings something, under a license Tisty does not take: Zlib."],
    ["library", "mermaid@11", "It needs a library this Tisty does not bring: mermaid@11."],
    [
      "malformed",
      null,
      "The package is not a plugin Tisty can read: its manifest or its files are wrong.",
    ],
    ["tooMuch", null, "The package is too big for a plugin, or holds a link to elsewhere."],
  ] as const)("says in words why a %s package was refused", async (code, about, said) => {
    ipc.install = { kind: "refused", code, about } satisfies Looked;
    const { onCard } = await mount(shelf([entry()]));
    await choose("Kanban Board");

    await userEvent.click(screen.getByRole("button", { name: t("pluginInstallGo") }));

    const alert = (await screen.findByRole("alert")).textContent;
    expect(alert).toBe(said);
    expect(alert).not.toContain("folder");
    expect(onCard).not.toHaveBeenCalled();
  });

  it.each([
    [
      "tistyOther",
      "1.62.0",
      "explorerNewer",
      "It needs Tisty 1.62.0 or newer. Update Tisty first.",
    ],
    ["systemOther", "Windows", "explorerNewer", "It runs on Windows, not on this system."],
    ["withdrawn", null, "explorerNewerWithdrawn", "Tisty offers you an earlier version."],
  ] as const)(
    "offers an older version saying why not the newest: %s",
    async (code, about, title, why) => {
      ipc.install = card satisfies Looked;
      const { onCard } = await mount(shelf([entry({ newest: { version: "2.0.0", code, about } })]));
      await choose("Kanban Board");

      expect(screen.getByText(new RegExp(`${fill("pluginVersion", "1.0.0")} ·`))).toBeTruthy();
      const note = document.querySelector("[data-note]")?.textContent;
      expect(note).toContain(fill(title, "2.0.0"));
      expect(note).toContain(why);
      await userEvent.click(screen.getByRole("button", { name: t("pluginInstallGo") }));
      await waitFor(() => expect(onCard).toHaveBeenCalledWith(card));
    },
  );

  it("shows one with no version for this computer, says why and does not install it", async () => {
    const newest = { version: "1.0.0", code: "apiAhead", about: "2.0.0" };
    await mount(shelf([entry({ opens: false, newest })]));
    await choose("Kanban Board");

    const note = document.querySelector("[data-note]")?.textContent;
    expect(note).toContain(t("explorerNoneRuns"));
    expect(note).toContain(fill("pluginNoApiAhead", "2.0.0"));
    const go = screen.getByRole("button", { name: t("pluginInstallGo") }) as HTMLButtonElement;
    expect(go.disabled).toBe(true);
    await userEvent.click(go);
    expect(called("directory_install")).toHaveLength(0);
  });

  it("says nothing of a newer one when the newest is offered, or when it is already installed", async () => {
    const newest = { version: "2.0.0", code: "tistyOther", about: "1.62.0" };
    const all = [entry(), entry({ id: "mood", name: "Mood", installed: "1.0.0", newest })];
    await mount(shelf(all));

    for (const name of ["Kanban Board", "Mood"]) {
      await choose(name);
      expect(document.querySelector("[data-note]")).toBeNull();
      await userEvent.click(screen.getByRole("button", { name: new RegExp(t("explorerBack")) }));
    }
  });

  it("disables the button of an entry already installed", async () => {
    await mount(shelf([entry({ installed: "1.0.0" })]));
    await choose("Kanban Board");

    const button = screen.getByRole("button", {
      name: fill("explorerInstalledAt", "1.0.0"),
    }) as HTMLButtonElement;

    expect(button.disabled).toBe(true);
    await userEvent.click(button);
    expect(called("directory_install")).toHaveLength(0);
  });
});
