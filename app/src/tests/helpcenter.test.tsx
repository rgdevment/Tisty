import { readdirSync, readFileSync } from "node:fs";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { HelpEntry, HelpPictures } from "../guide/calls";
import {
  aimedAt,
  cameFrom,
  describedBy,
  dressed,
  forTheWindow,
  linkedHere,
  searched,
  sectionsOf,
  suggestedFor,
} from "../guide/help";
import { adopt } from "../locales";
import { articleOf, TABS } from "../settingsPages";
import { inTheRepo } from "./repo";

const ENTRIES: HelpEntry[] = [
  { slug: "", title: "Tisty's help", section: "", order: 0 },
  { slug: "tasks", title: "Tasks", section: "Tasks", order: 1 },
  { slug: "sync-and-backup", title: "Sync and backup", section: "Your data", order: 2 },
];

const BODIES: Record<string, string> = {
  "": "Home.",
  tasks: "A task is something to do. It closes and goes to the archive.",
  "sync-and-backup": "## Encrypting your cloud\n\nYour phrase opens the cloud on another computer.",
};

const GUIDE = "# Guide\n\n## At a glance\n\nShort.\n\n## Pens\n\nA highlighter pen.";

const ipc = vi.hoisted(() => ({
  pictures: { weighs: 2_100_000, missing: 2_100_000, kept: {} } as HelpPictures,
  fetched: 0,
  left: 0,
  opened: [] as string[],
}));

vi.mock("../core", async (original) => ({
  ...(await original<typeof import("../core")>()),
  openLink: (url: string) => {
    ipc.opened.push(url);
    return Promise.resolve();
  },
}));

vi.mock("../guide/calls", async (original) => ({
  ...(await original<typeof import("../guide/calls")>()),
  helpPages: () => Promise.resolve(ENTRIES),
  helpPage: (_: boolean, slug: string) => Promise.resolve(BODIES[slug] ?? null),
  helpPictures: () => Promise.resolve(ipc.pictures),
  helpPicturesFetch: () => {
    ipc.fetched += 1;
    return Promise.resolve({ ...ipc.pictures, missing: ipc.left });
  },
  helpReference: () => Promise.resolve(GUIDE),
  helpReferenceHere: () => Promise.resolve(GUIDE),
  helpDrawn: (body: string) => Promise.resolve(`<p>${body.length}</p>`),
  helpAnchors: () => Promise.resolve([["guide"], ["pens"]]),
}));

// The page's links are stood in for by buttons that say where they lead.
vi.mock("../ui/Page", () => ({
  default: ({ label, onHere }: { label: string; onHere?: (id: string) => void }) => (
    <section aria-label="page">
      <h2>{label}</h2>
      <button type="button" onClick={() => onHere?.("help/markdown:pens")}>
        to the pens
      </button>
      <button type="button" onClick={() => onHere?.("help/markdown:gone/somewhere")}>
        to a page the guide lacks
      </button>
      <button type="button" onClick={() => onHere?.("help/tasks")}>
        to the tasks
      </button>
    </section>
  ),
}));

import Help from "../ui/Help";

const help = inTheRepo("docs/help");
const pages = readdirSync(help).filter((one) => one.endsWith(".md"));
const slugOf = (page: string) =>
  page
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .replace(/[^a-z0-9.]+/g, "-")
    .replace(/\./g, "")
    .replace(/^-+|-+$/g, "");
const fileOf = (slug: string) => pages.find((one) => slugOf(one.replace(/\.md$/, "")) === slug);

describe("what the help offers for where you were", () => {
  it("names the screen the help was asked from", () => {
    expect(cameFrom({ named: "keeping", tab: "security" })).toBe("keeping:security");
    expect(cameFrom({ named: "keeping" })).toBe("keeping:summary");
    expect(cameFrom({ named: "docs" })).toBe("docs");
    expect(cameFrom({})).toBe("tasks");
    expect(cameFrom({ named: "help", from: "keeping:security" })).toBe("keeping:security");
  });

  it("points only at pages and sections the help really has, in both languages", () => {
    for (const from of [
      ...TABS.map((tab) => `keeping:${tab}`),
      "docs",
      "tasks",
      "archive",
      "pickup",
    ]) {
      for (const tongue of ["en", "es"]) {
        adopt(tongue);
        for (const one of suggestedFor(from)) {
          const file = fileOf(one.slug);
          expect(file, `${from} → ${one.slug}`).toBeTruthy();
          if (!one.heading || !file) continue;
          const text = readFileSync(`${help}/${file}`, "utf8");
          expect(text, `${one.slug} has no «${one.heading}»`).toMatch(
            new RegExp(`^#{2,4} ${one.heading}$`, "m"),
          );
        }
      }
    }
  });

  it("links every settings page to an article and section the help really has", () => {
    for (const tab of TABS) {
      for (const tongue of ["en", "es"]) {
        adopt(tongue);
        const one = articleOf(tab);
        if (!one) continue;
        const file = fileOf(one.slug);
        expect(file, `${tab} → ${one.slug}`).toBeTruthy();
        if (!one.heading || !file) continue;
        const text = readFileSync(`${help}/${file}`, "utf8");
        expect(text, `${one.slug} has no «${one.heading}»`).toMatch(
          new RegExp(`^#{2,4} ${one.heading}$`, "m"),
        );
      }
    }
  });

  it("suggests the agents and the sync articles from Pick up", () => {
    adopt("en");
    expect(suggestedFor("pickup").map((one) => one.slug)).toEqual([
      "agents-and-mcp",
      "sync-and-backup",
    ]);
    expect(suggestedFor("pickup")).not.toEqual(suggestedFor("tasks"));
    expect(cameFrom({ named: "pickup" })).toBe("pickup");
  });

  it("falls back to the tasks when the screen has nothing of its own", () => {
    adopt("en");
    expect(suggestedFor("nowhere")).toEqual(suggestedFor("tasks"));
  });
});

afterEach(() => adopt());

describe("reading the help", () => {
  it("groups pages by section and leaves the home out", () => {
    expect(sectionsOf(ENTRIES).map(([section]) => section)).toEqual(["Tasks", "Your data"]);
  });

  it("finds a page whatever the accents and puts a title match first", () => {
    const found = searched(ENTRIES, BODIES, "frase phrase");
    expect(found).toEqual([]);
    expect(searched(ENTRIES, BODIES, "PHRASE")[0]?.entry.slug).toBe("sync-and-backup");
    expect(searched(ENTRIES, BODIES, "tasks")[0]?.entry.slug).toBe("tasks");
    expect(
      searched([{ ...ENTRIES[1], title: "Tareas" }], { tasks: "Fácil" }, "facil"),
    ).toHaveLength(1);
  });

  it("turns links to other pages into anchors here and stands in for a picture not yet here", () => {
    expect(
      linkedHere("See [Tasks](help:tasks#closing) and [Sync](help:sync-and-backup).", false),
    ).toBe("See [Tasks](#help/tasks/closing) and [Sync](#help/sync-and-backup).");
    // Written, in English or not → what the window reads.
    const guide: [string, boolean, string][] = [
      [
        "[t](https://markdown.tisty.app/tables#column-types)",
        false,
        "[t](#help/markdown:tables/column-types)",
      ],
      [
        "[t](https://markdown.tisty.app/es/tablas#tipos-de-columna)",
        true,
        "[t](#help/markdown:tablas/tipos-de-columna)",
      ],
      [
        "[f](https://markdown.tisty.app/es/diagramas-formulas-y-widgets#f%C3%B3rmulas)",
        true,
        "[f](#help/markdown:diagramas-formulas-y-widgets/fórmulas)",
      ],
      ["[g](https://markdown.tisty.app/escaping)", false, "[g](#help/markdown:escaping)"],
      ["[g](https://markdown.tisty.app/)", false, "[g](#help/markdown:index)"],
      ["[g](https://markdown.tisty.app/es)", true, "[g](#help/markdown:index)"],
      [
        "[g](https://markdown.tisty.app/es/?q=x#etiquetas)",
        true,
        "[g](#help/markdown:index/etiquetas)",
      ],
      [
        "[o](https://markdown.tisty.app/es/tablas)",
        false,
        "[o](https://markdown.tisty.app/es/tablas)",
      ],
      ["[o](https://markdown.tisty.app/tables)", true, "[o](https://markdown.tisty.app/tables)"],
      [
        "<https://markdown.tisty.app/tables>",
        false,
        "[https://markdown.tisty.app/tables](#help/markdown:tables)",
      ],
      [
        "[t]: https://markdown.tisty.app/tables#column-types",
        false,
        "[t]: #help/markdown:tables/column-types",
      ],
      ["[p](https://www.tisty.app/docs/pages-and-pdf/)", false, "[p](#help/pages-and-pdf)"],
      [
        "[p](https://www.tisty.app/es/ayuda/editor-markdown/#tablas)",
        true,
        "[p](#help/editor-markdown/tablas)",
      ],
      ["[s](https://www.tisty.app/download/)", false, "[s](https://www.tisty.app/download/)"],
      ["[s](https://example.com/docs/tasks/)", false, "[s](https://example.com/docs/tasks/)"],
    ];
    for (const [written, spanish, read] of guide)
      expect(linkedHere(written, spanish), written).toBe(read);
    expect(aimedAt("help/markdown:tablas/tipos-de-columna")).toEqual({
      slug: "markdown:tablas",
      anchor: "tipos-de-columna",
    });
    expect(aimedAt("help/tasks/closing")).toEqual({ slug: "tasks", anchor: "closing" });
    expect(aimedAt("help/tasks")).toEqual({ slug: "tasks", anchor: null });
    expect(aimedAt("colours")).toBeNull();
    const pictures: HelpPictures = {
      weighs: 2,
      missing: 1,
      kept: { "https://x.invalid/a.png": "/tmp/a.png" },
    };
    const html = dressed(
      '<p><img src="https://x.invalid/a.png" alt="A"><img src="https://x.invalid/b.png" alt="B"></p>',
      pictures,
      (path) => `asset://${path}`,
      (alt) => `Picture: ${alt}`,
    );
    expect(html).toContain('src="asset:///tmp/a.png"');
    expect(html).toContain('<span class="picture-away">Picture: B</span>');
  });

  it("leaves installing to tisty.app, since whoever opens it here has Tisty", () => {
    const both = [
      ...ENTRIES,
      {
        slug: "installation",
        title: "Installation",
        section: "Getting started",
        order: 3,
      },
    ];
    expect(forTheWindow(both).map((one) => one.slug)).not.toContain("installation");
  });

  it("describes a page by its first plain sentence", () => {
    expect(describedBy("> [!NOTE]\n> skip\n\nThe [first](x) words, **here**.")).toBe(
      "The first words, here.",
    );
  });
});

describe("the help inside the window", () => {
  it("opens on its home, finds a page and opens it", async () => {
    render(<Help from="keeping:security" />);
    expect(
      await screen.findByRole("heading", { name: "What would you like to know?" }),
    ).toBeTruthy();
    expect(await screen.findByRole("button", { name: "Encrypting your cloud" })).toBeTruthy();
    await userEvent.type(screen.getByLabelText("Search the whole help, offline too"), "archive");
    const results = screen.getByRole("region", { name: "Search the whole help, offline too" });
    await userEvent.click(await within(results).findByRole("button", { name: /^Tasks/ }));
    expect(await screen.findByRole("heading", { name: "Tasks" })).toBeTruthy();
  });

  it("offers the pictures once, downloads them on asking and lets them wait", async () => {
    const { unmount } = render(<Help />);
    expect(await screen.findByText(/Download 2.1 MB of pictures/)).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "Download" }));
    await waitFor(() => expect(ipc.fetched).toBe(1));
    await waitFor(() => expect(screen.queryByText(/of pictures/)).toBeNull());
    unmount();

    render(<Help />);
    await screen.findByText(/of pictures/);
    await userEvent.click(screen.getByRole("button", { name: "Not now" }));
    expect(screen.queryByText(/of pictures/)).toBeNull();
  });

  it("says so when only some pictures came, and keeps offering the rest", async () => {
    ipc.left = 400_000;
    render(<Help />);
    await userEvent.click(await screen.findByRole("button", { name: "Download" }));
    expect(await screen.findByText(/Some pictures could not be downloaded/)).toBeTruthy();
    expect(screen.getByText(/of pictures/)).toBeTruthy();
    ipc.left = 0;
  });

  it("finds the Markdown reference's topics too and opens one inside its guide", async () => {
    render(<Help />);
    await userEvent.type(
      await screen.findByLabelText("Search the whole help, offline too"),
      "highlighter",
    );
    const results = screen.getByRole("region", { name: "Search the whole help, offline too" });
    await userEvent.click(await within(results).findByRole("button", { name: /^Pens/ }));
    expect(await screen.findByRole("heading", { name: "Pens" })).toBeTruthy();
    const nav = screen.getByRole("navigation", { name: "Topics" });
    expect(within(nav).getByRole("button", { current: "page" }).textContent).toBe("Pens");
  });

  it("opens a guide page from a help link here, and one the guide lacks on the site", async () => {
    render(<Help />);
    await userEvent.click((await screen.findAllByRole("button", { name: /Tisty's Markdown/ }))[0]);
    await userEvent.click(await screen.findByRole("button", { name: "to the pens" }));
    expect(await screen.findByRole("heading", { name: "Pens" })).toBeTruthy();

    ipc.opened.length = 0;
    await userEvent.click(screen.getByRole("button", { name: "to a page the guide lacks" }));
    expect(ipc.opened).toEqual(["https://markdown.tisty.app/gone#somewhere"]);

    await userEvent.click(screen.getByRole("button", { name: "to the tasks" }));
    expect(await screen.findByRole("heading", { name: "Tasks" })).toBeTruthy();
  });

  it("reads Tisty's Markdown in the same help, walking on to the next page", async () => {
    render(<Help />);
    await userEvent.click((await screen.findAllByRole("button", { name: /Tisty's Markdown/ }))[0]);
    expect(await screen.findByRole("heading", { name: "Tisty's Markdown" })).toBeTruthy();
    const nav = screen.getByRole("navigation", { name: "Topics" });
    expect(within(nav).getByRole("button", { name: "Tasks" })).toBeTruthy();
    const steps = screen.getByRole("navigation", { name: "Previous · Next" });
    await userEvent.click(within(steps).getByRole("button", { name: "Pens" }));
    expect(await screen.findByRole("heading", { name: "Pens" })).toBeTruthy();
    await userEvent.click(within(nav).getByRole("button", { name: "Start" }));
    expect(
      await screen.findByRole("heading", { name: "What would you like to know?" }),
    ).toBeTruthy();
  });
});
