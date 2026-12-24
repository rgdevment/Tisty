import assert from "node:assert/strict";
import { type TestContext, test } from "node:test";
import { lookIn, refuses, tisty } from "../../sdk/simulated.mjs";
import { en } from "../../src/words/en.ts";
import { es } from "../../src/words/es.ts";
import { asked, eventually, LENT, resized, SEQUENCE, said, TEXT } from "../diagrams.ts";

async function unread(t: TestContext) {
  const says = { readable: false };
  const mine = await tisty(t, {
    uses: LENT,
    answers: {
      "block.get": () =>
        says.readable
          ? { source: SEQUENCE, asks: false, opens: false, language: "mermaid" }
          : refuses("failed")(),
    },
  });
  const frame = await mine.open("window.html");
  await resized(frame, 1000, 700);
  const alert = frame.getByRole("alert");
  await alert.waitFor();
  return {
    mine,
    frame,
    alert,
    says,
    retry: frame.getByRole("button", { name: en.retry, exact: true }),
    text: frame.getByLabel(TEXT, { exact: true }),
  };
}

test("a diagram that could not be read says why and offers to read it again", async (t) => {
  const page = await unread(t);

  assert.equal(await page.alert.textContent(), `${en.notRead} ${said("failed")}`);
  assert.equal(await page.retry.isEnabled(), true);
  assert.equal(await page.text.count(), 0);
});

test("trying again reads it, and shows the diagram once it can", async (t) => {
  const page = await unread(t);
  await page.retry.click();
  await eventually(() => asked(page.mine, "block.get").length === 2, "not read again");
  assert.equal(await page.alert.textContent(), `${en.notRead} ${said("failed")}`);
  page.says.readable = true;

  await page.retry.click();

  await page.text.waitFor();
  assert.equal(await page.text.inputValue(), SEQUENCE);
  assert.equal(await page.retry.count(), 0);
});

test("a new look is heard while the diagram is still unread", async (t) => {
  const page = await unread(t);

  await page.mine.ask(page.frame, "look.changed", { ...lookIn("es"), dark: true });

  await eventually(
    async () => ((await page.alert.textContent()) ?? "").startsWith(es.notRead),
    "the words did not change",
  );
});
