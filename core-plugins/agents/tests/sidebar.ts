import type { TestContext } from "node:test";
import type { Frame } from "playwright-core";
import type { TreeRow } from "tisty-api";
import { type Answers, lookIn, type Mine, tisty } from "../sdk/simulated.mjs";
import { called, docCard, folder, hook, hookLook, meter, quiet, row, state } from "./agents.ts";

const WARNING = { slow: true, unchecked: 0, most: null, lastAt: null };

/** What the simulated Tisty holds for the sidebar; a test changes it between two tellings. */
export interface Held {
  made: string | null;
}

export const sidebarAnswers = (held: Held = { made: "new-doc" }): Answers => {
  const created = () => ({ answer: held.made ? "done" : "declined", id: held.made }) as const;
  return {
    "agents.check": () => state({ home: "mine" }),
    "agents.list": { items: [row("a")], next: null },
    "agents.getMeters": {
      hooks: [meter({ doc: "guard", warning: WARNING })],
      skills: [],
      countsSkills: true,
    },
    "agents.listHooks": { items: [hook("guard")], next: null },
    "agents.getHook": hookLook({ state: "registered" }),
    "docs.listFolders": {
      items: [folder("g", "root", "Global"), folder("claude", "mine")],
      next: null,
    },
    "docs.list": ({ after }) =>
      after
        ? { items: [docCard("second", "claude")], next: null }
        : {
            items: [
              docCard("first", "mine"),
              docCard("old", "mine", { archived: true }),
              docCard("page", "mine", { pageOf: "first" }),
            ],
            next: "d2",
          },
    "agents.createRule": created,
    "agents.createSkill": created,
    "agents.createHook": created,
  };
};

/** The rows Tisty took, each time it was told them. */
export const told = (mine: Mine) =>
  called(mine, "tree.show")
    .filter((one) => one.refused === null)
    .map((one) => one.args as { tree: string; rows: readonly TreeRow[] });
export const shown = (mine: Mine) => told(mine).length;

interface How {
  readonly answers?: Answers;
  readonly without?: readonly string[];
}

/** The page behind the sidebar, open and done with what it does on opening. */
export async function sidebar(t: TestContext, { answers, without }: How = {}) {
  const held: Held = { made: "new-doc" };
  const mine = await tisty(t, { without, answers: { ...sidebarAnswers(held), ...answers } });
  const page: Frame = await mine.open("index.html");
  await quiet(mine);
  return {
    mine,
    page,
    held,
    run: async (command: string, choice?: string | null) => {
      const said = await mine.ask(page, "command.run", {
        command,
        choice: choice as string | undefined,
      });
      await quiet(mine);
      return said;
    },
    changed: async (kind: "docs" | "tasks" | "sync") => {
      await mine.ask(page, "events.changed", { kind, items: [], more: false });
      await quiet(mine);
    },
    worn: async (language: string) => {
      await mine.ask(page, "look.changed", lookIn(language));
      await quiet(mine);
    },
  };
}
