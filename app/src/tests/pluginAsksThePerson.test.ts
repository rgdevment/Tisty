import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { isWrite } from "../../../templates/plugin/sdk/line";
import { patienceFor } from "../../../templates/plugin/sdk/patience";
import type { OpenPlugin } from "../api/pluginOpened";
import { importsAgents } from "../plugins/agentsImporting";
import { writesAgents, writesHooks } from "../plugins/agentsProposing";
import type { Methods, Wiring } from "../plugins/bridge";
import { handOf } from "../plugins/gesture";
import { asksTargets } from "../plugins/linkedAsking";
import { proposes } from "../plugins/linkedProposing";
import { asksPermissions } from "../plugins/permissions";
import { runs } from "../plugins/processAsking";
import { saves } from "../plugins/saving";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  callToken: () => "token",
}));

const CONTRACT = JSON.parse(
  readFileSync(resolve(process.cwd(), "../packages/tisty-api/contract/openrpc.json"), "utf8"),
) as { methods: { name: string; "x-tisty-asks-the-person"?: boolean }[] };

const plugin = { id: "acme", name: "Acme", granted: [], hears: [] } as unknown as OpenPlugin;
const hand = handOf(() => true);

const tables: Methods[] = [
  asksTargets(plugin, hand),
  proposes(plugin, hand),
  asksPermissions(plugin.id, { methods: {} } as unknown as Wiring),
  runs(plugin, hand),
  saves(
    plugin.id,
    () => true,
    hand,
    () => "name",
  ),
  writesAgents(plugin, hand),
  writesHooks(plugin, hand),
  importsAgents(plugin, hand),
];

const patient = tables
  .flatMap((table) => Object.entries(table))
  .filter(([, method]) => method.patient)
  .map(([name]) => name)
  .sort();

describe("the methods that ask the person", () => {
  it("are the ones a plugin never gives up on, beside the ones that write", () => {
    const lasting = CONTRACT.methods
      .map(({ name }) => name)
      .filter((name) => patienceFor(name) === null && !isWrite(name));
    expect(lasting.sort()).toEqual(patient);
  });

  it("are the ones the contract marks, among those it declares", () => {
    const declared = CONTRACT.methods.filter((one) => patient.includes(one.name));
    const marked = CONTRACT.methods.filter((one) => one["x-tisty-asks-the-person"] === true);
    expect(marked.length).toBeGreaterThan(0);
    expect(declared.map((one) => one.name)).toEqual(marked.map((one) => one.name));
  });
});
