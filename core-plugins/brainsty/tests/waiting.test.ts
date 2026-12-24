import { afterEach, expect, it, vi } from "vitest";
import { waiting } from "../src/ui/waiting.ts";

afterEach(() => vi.restoreAllMocks());

it("stays silent until a view of any plugin would say it is opening, and says it at once after that", () => {
  const clock = vi.spyOn(performance, "now").mockReturnValue(120);
  const draw = waiting();
  expect(draw().style.animationDelay).toBe("180ms");
  clock.mockReturnValue(900);
  expect(draw().style.animationDelay).toBe("0ms");
});
