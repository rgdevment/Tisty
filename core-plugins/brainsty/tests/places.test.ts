import { beforeEach, describe, expect, it, vi } from "vitest";

const call = vi.hoisted(() => vi.fn());
vi.mock("../sdk/bridge.ts", async (real) => ({ ...(await real<object>()), call }));

vi.mock("../src/ui/graph/drawing.ts", () => ({ drawNetwork: () => null }));

import { Refused } from "../sdk/bridge.ts";
import { openFile, openThere, showInFolder } from "../src/api/places.ts";
import { why } from "../src/view.ts";
import { t } from "../src/words/index.ts";
import { neuronOf } from "./shapes.ts";

beforeEach(() => {
  call.mockReset();
});

describe("what the view asks of Tisty's window", () => {
  it("goes on when Tisty refuses to open what was chosen", async () => {
    const warned = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    call.mockRejectedValue(new Refused("denied"));

    openThere(neuronOf({ id: "doc-1", kind: "doc", title: "One" }));

    await vi.waitFor(() => expect(warned).toHaveBeenCalled());
    expect(call).toHaveBeenCalledWith("ui.open", { kind: "doc", id: "doc-1" });
    warned.mockRestore();
  });

  it("says a file was not opened when Tisty refuses, and nothing when it opened", async () => {
    call.mockRejectedValueOnce(new Refused("denied")).mockResolvedValueOnce(null);

    await expect(openFile("attachments/map.png")).rejects.toThrow("denied");
    await expect(showInFolder("attachments/map.png")).resolves.toBeUndefined();
    expect(call.mock.calls.map(([method]) => method)).toEqual(["ui.open", "ui.open"]);
  });

  it("hands on Tisty's own words for a refusal, and the view's own when it sends none", () => {
    const said = "Your computers do not run the same version of Tisty.";
    expect(why(new Refused("behind", { said }), "brainstyFailed")).toBe(said);
    for (const one of [new Refused("failed"), new Error("timeout"), null, "failed"])
      expect(why(one, "brainstyFailed")).toBe(t("brainstyFailed"));
  });
});
