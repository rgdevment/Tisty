import { afterEach, describe, expect, it, vi } from "vitest";
import { edgesOf, type Step, seeded } from "../src/ui/brainsty/settling";
import { neuronOf } from "./shapes";

afterEach(() => {
  self.onmessage = null;
  vi.restoreAllMocks();
});

describe("the layout worker", () => {
  it("answers what it is asked with the settled places, handing their memory over", async () => {
    const posted = vi.spyOn(self, "postMessage").mockImplementation(() => undefined);
    await import("../src/ui/brainsty/layout.worker");
    const nodes = ["a", "b", "c"].map((id) => neuronOf({ id, kind: "task", title: id }));

    self.onmessage?.({
      data: { ...seeded(nodes), edges: edgesOf([[0, 1, 0]]) },
    } as MessageEvent);

    const [step, options] = posted.mock.calls.at(-1) as unknown as [
      Step,
      { transfer: ArrayBuffer[] },
    ];
    expect(step.done).toBe(true);
    expect(step.x).toHaveLength(3);
    expect(options.transfer).toEqual([step.x.buffer, step.y.buffer]);
  });
});
