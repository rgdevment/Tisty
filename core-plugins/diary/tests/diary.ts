import type { TestContext } from "node:test";
import type { Frame } from "playwright-core";
import { tisty } from "../sdk/simulated.mjs";

export { eventually } from "../sdk/simulated.mjs";

export const SHOWN = "2026-01-01-sheet.md";
export const written = (id = SHOWN) => ({ id, print: "0".repeat(64) });

type Mine = Awaited<ReturnType<typeof tisty>>;

export const asked = (mine: Mine, method: Parameters<Mine["asked"]>[0]) => mine.asked(method);

/** What the simulated Tisty says of a refusal, as the real one does in the language of the person. */
export const saidOf = (why: string) => `What Tisty says of ${why}, in the language of the person.`;

export const reasonOf = (said: { readonly refused: { readonly data: unknown } | null }) =>
  (said.refused?.data as { readonly reason?: string } | undefined)?.reason;

export function pageOf(frame: Frame) {
  return {
    frame,
    text: frame.locator("textarea"),
    send: frame.locator(".send"),
    stick: frame.locator(".stick"),
    trouble: frame.locator("p"),
  };
}

export async function sheet(t: TestContext, how: Parameters<typeof tisty>[1] = {}) {
  const mine = await tisty(t, {
    ...how,
    answers: { "docs.addEntry": written(), ...how.answers },
  });
  const page = pageOf(await mine.open("sheet.html"));
  await page.send.waitFor();
  return { mine, ...page };
}

export const on = (frame: Frame, system: "Windows" | "Macintosh") =>
  frame.evaluate((said) => {
    Object.defineProperty(navigator, "userAgent", { configurable: true, get: () => said });
  }, system);
