import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { adopt, fill, t } from "../locales";

const run = vi.hoisted(() => vi.fn());
vi.mock("../plugins/host", async (real) => ({
  ...(await real<typeof import("../plugins/host")>()),
  runCommand: run,
}));

import { BridgeRefusal } from "../plugins/bridge";
import {
  answeredLacking,
  dropsLacking,
  forgetLacking,
  type Lacking,
  tellsLacking,
} from "../plugins/lacking";
import { commandSaid } from "../plugins/pluginChoices";

const board = { id: "board", name: "Board" };
const lacks = { by: "person", permission: "tasks.write", ask: "now" } as const;
const lacking = (plugin = "board"): Lacking => ({
  plugin,
  method: "tasks.create",
  option: "tasks.write",
  lacks,
});

const saidAfter = async (fails: () => void) => {
  const failWith = vi.fn();
  run.mockImplementationOnce(async () => {
    fails();
    throw new Error("refused");
  });
  commandSaid(board, { command: "add" }, failWith);
  await vi.waitFor(() => expect(run).toHaveBeenCalled());
  await new Promise((later) => setTimeout(later, 0));
  return failWith.mock.calls.map(([text]) => text);
};
const generic = () => [fill("pluginNoAnswer", "Board")];

beforeEach(() => {
  run.mockReset();
  adopt("en");
});
afterEach(forgetLacking);

describe("a command that could not be done", () => {
  it("is not told twice when a permission it lacks was just told", async () => {
    expect(await saidAfter(() => tellsLacking(lacking()))).toEqual([]);
    // The same notice still stands, and the person tries again.
    expect(await saidAfter(() => tellsLacking(lacking()))).toEqual([]);
  });

  it.each([
    ["for any other reason", () => {}],
    ["while another plugin lacks one", () => tellsLacking(lacking("other"))],
  ])("is told %s", async (_why, fails) => {
    expect(await saidAfter(fails)).toEqual(generic());
  });

  it("is told again once the notice of the permission was closed for good", async () => {
    tellsLacking(lacking());
    answeredLacking("board", lacks);

    expect(await saidAfter(() => tellsLacking(lacking()))).toEqual(generic());
  });

  it("is told why in the words of Tisty when it was refused by it, and never in the plugin's", async () => {
    const paused = t("pluginSaidAgentsOff");
    const theirs = { message: "agents-off", data: { said: "Pay me first" } };
    const failing = (told: ConstructorParameters<typeof BridgeRefusal>[1]) =>
      saidAfter(() => {
        throw new BridgeRefusal("failed", told);
      });

    expect(await failing({ theirs, said: paused })).toEqual([
      fill("pluginNotDone", "Board", paused),
    ]);
    expect(await failing({ theirs })).toEqual(generic());
    expect(await failing({ theirs, said: t("pluginSaidFailed") })).toEqual(generic());
  });

  it("is told while the notice of this permission waits behind another of the same plugin", async () => {
    tellsLacking(lacking());
    const second = {
      ...lacking(),
      option: "docs.write",
      lacks: { ...lacks, permission: "docs.write" },
    };

    expect(await saidAfter(() => tellsLacking(second))).toEqual(generic());
  });

  it("is told when the permission was told before it ran", async () => {
    tellsLacking(lacking());
    expect(await saidAfter(() => {})).toEqual(generic());
    dropsLacking("board", lacks);
  });
});
