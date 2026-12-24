import assert from "node:assert/strict";
import { test } from "node:test";
import type { AgentRow, TreeRow } from "tisty-api";
import { becomes, doc, factOf, quiet, readOf, roomy, row, sent } from "../agents.ts";
import { sidebar, told } from "../sidebar.ts";

const MADE = "2026-01-01-card.md";

const rulesOf = (rows: readonly TreeRow[]): readonly string[] =>
  rows.flatMap((one) => [
    ...(one.kind === "section" && one.id === "rules"
      ? one.rows.flatMap((group) => (group.rows ?? []).map((held) => held.id ?? ""))
      : []),
    ...(one.kind === "folder" ? rulesOf(one.rows ?? []) : []),
  ]);

test("a new rule made from the sidebar opens, shows in the rows and has its card", async (t) => {
  const rows: AgentRow[] = [row("a")];
  const { mine, run } = await sidebar(t, {
    answers: {
      "agents.list": () => ({ items: [...rows], next: null }),
      "agents.createRule": ({ to }) => {
        rows.push(row(MADE, { level: to }));
        return { answer: "done", id: MADE };
      },
      "agents.get": () => doc({ level: "codex", name: MADE }),
      "docs.get": readOf("Use tabs"),
    },
  });
  const drawn = () => rulesOf(told(mine).at(-1)?.rows ?? []);
  assert.deepEqual(drawn(), ["a"]);

  await run("rule-new", "codex");

  assert.deepEqual(sent(mine, "ui.open"), [{ kind: "doc", id: MADE }]);
  await becomes(drawn, ["a", MADE]);
  const opened = await mine.open("card.html");
  await roomy(opened);
  await quiet(mine);
  await becomes(() => factOf(opened, "Read by"), "Claude Code");
});
