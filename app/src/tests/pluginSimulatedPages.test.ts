import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import * as template from "../../../create-tisty-plugin/template/sdk/simulated.mjs";
import type { OpenPlugin } from "../api/pluginOpened";
import { importsAgents } from "../plugins/agentsImporting";
import { writesAgents, writesHooks } from "../plugins/agentsProposing";
import type { Methods } from "../plugins/bridge";
import type { Hand } from "../plugins/gesture";
import { asksTargets } from "../plugins/linkedAsking";
import { proposes } from "../plugins/linkedProposing";
import { checks, reads } from "../plugins/methods";
import { notices } from "../plugins/noticing";
import { copies, leaves, opens } from "../plugins/opening";
import { runs, TRY_METHOD } from "../plugins/processAsking";
import { rounds } from "../plugins/rounds";
import { saves } from "../plugins/saving";

const { PAGES } = template as unknown as { PAGES: Record<string, readonly string[]> };

const plugin = { id: "demo", granted: [], off: [] } as unknown as OpenPlugin;
const hand = {} as Hand;
const GIVEN: Record<string, Methods> = {
  asksTargets: asksTargets(plugin, hand),
  checks: checks(plugin),
  copies: copies(plugin.id, () => true, hand),
  importsAgents: importsAgents(plugin, hand),
  leaves: leaves(undefined, () => true),
  notices: notices(plugin.id),
  opens: opens(plugin.id, () => true, hand),
  proposes: proposes(plugin, hand),
  rounds: rounds(plugin.id, () => true),
  runs: runs(plugin, hand),
  saves: saves(
    plugin.id,
    () => true,
    hand,
    () => "",
  ),
  writesAgents: writesAgents(plugin, hand),
  writesHooks: writesHooks(plugin, hand),
};
const FILES: Record<string, string> = {
  main: "PluginHost.tsx",
  view: "PluginStage.tsx",
  block: "blocks.ts",
  "block-window": "BlockWindow.tsx",
  "block-picture": "pictures.ts",
  sheet: "PluginSheet.tsx",
  card: "PluginCard.tsx",
};

const read = (name: string) => readFileSync(resolve(process.cwd(), "src/plugins", name), "utf8");
const constants = new Map(
  ["blocks.ts", "sheetHold.ts", "sheets.ts", "cards.ts", ...Object.values(FILES)].flatMap((name) =>
    [...read(name).matchAll(/const ([A-Z_]+) = "((?:block|sheet|card)\.[a-zA-Z]+)"/g)].map(
      ([, constant, said]) => [constant, said] as const,
    ),
  ),
);

const givenBy = (code: string): string[] => {
  const built = Object.entries(GIVEN).flatMap(([name, methods]) => {
    if (code.includes(`${name}(owner, asking)[TRY_METHOD]`)) return [TRY_METHOD];
    return new RegExp(`\\b${name}\\(`).test(code) ? Object.keys(methods) : [];
  });
  const own = [...code.matchAll(/(?:methods)?\[([A-Z_]+)\](?:: \{| = \{)/g)].flatMap(
    ([, name]) => constants.get(name) ?? [],
  );
  return [...built, ...own];
};

describe("the pages of the simulated Tisty", () => {
  const everywhere = Object.keys(reads(plugin.id));
  const real = new Map<string, Set<string>>();
  for (const [page, file] of Object.entries(FILES))
    for (const method of givenBy(read(file)))
      if (!everywhere.includes(method))
        real.set(method, (real.get(method) ?? new Set<string>()).add(page));

  it("have each call that Tisty gives only to some, and no other", () => {
    const sorted = (pages: Iterable<string>) => [...pages].sort();
    expect(
      Object.fromEntries(Object.entries(PAGES).map(([name, all]) => [name, sorted(all)])),
    ).toEqual(Object.fromEntries([...real].map(([name, all]) => [name, sorted(all)])));
  });
});
