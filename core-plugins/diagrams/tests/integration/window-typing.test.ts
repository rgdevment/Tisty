import assert from "node:assert/strict";
import { type TestContext, test } from "node:test";
import { asked, diagramWindow, eventually, FLOW, quiet } from "../diagrams.ts";

const MAP = "mindmap\n  root((Viaje))\n    Ruta\n";
type Page = Awaited<ReturnType<typeof diagramWindow>>;

const FIELDS = [
  [
    "a shape",
    FLOW,
    async (page: Page) => {
      const shape = page.frame.locator(".react-flow__node").first();
      await shape.dblclick();
      const field = shape.locator("input");
      await field.pressSequentially("Pay");
      return field;
    },
  ],
  [
    "a field of the panel",
    FLOW,
    async (page: Page) => {
      await page.frame.locator(".react-flow__node").first().click();
      const field = page.frame.locator("aside input:not([type=checkbox])").first();
      await field.fill("Pay");
      return field;
    },
  ],
  [
    "an idea of the map",
    MAP,
    async (page: Page) => {
      await page.frame.locator("[data-idea]").first().dblclick();
      const field = page.frame.locator("[data-idea] ~ input, input:not(aside input)").first();
      await field.fill("Pay");
      return field;
    },
  ],
] as const;

const WAYS = [
  [
    "Control and S",
    (_: Page, field: { press(key: string): Promise<void> }) => field.press("Control+s"),
  ],
  ["the Save command", (page: Page) => page.save()],
] as const;

async function typing(t: TestContext, source: string, asks = false) {
  return diagramWindow(t, { source, asks });
}

for (const [where, source, type] of FIELDS)
  for (const [how, save] of WAYS)
    test(`${how} writes the words still being typed in ${where}`, async (t) => {
      const page = await typing(t, source);
      const field = await type(page);
      await page.saveable(true);
      assert.equal(await page.text.inputValue(), source);

      await save(page, field);

      await eventually(() => page.writes().length === 1, "not written");
      assert.match(page.writes()[0].source, /Pay/);
      assert.equal(await page.text.inputValue(), page.writes()[0].source);
      await page.says(null);
      await page.saveable(false);
      await quiet();
      assert.equal(page.writes().length, 1);
    });

test("words still being typed are proposed where Tisty asks first", async (t) => {
  const page = await typing(t, FLOW, true);
  const field = await FIELDS[1][2](page);
  await page.saveable(true);

  await field.press("Control+s");

  await eventually(() => page.proposals().length === 1, "nothing was proposed");
  assert.match(page.proposals()[0].source, /Pay/);
  assert.deepEqual(page.writes(), []);
});

test("a field left as it was writes nothing when saved", async (t) => {
  const page = await typing(t, FLOW);
  await page.frame.locator(".react-flow__node").first().dblclick();

  await page.frame.locator(".react-flow__node input").press("Control+s");
  await page.save();
  await quiet();

  assert.equal(asked(page.mine, "block.update").length, 0);
});
