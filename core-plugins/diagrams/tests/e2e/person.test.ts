import assert from "node:assert/strict";
import { test } from "node:test";
import { tisty } from "../../sdk/simulated.mjs";
import { en } from "../../src/words/en.ts";
import { argsOf, asked, eventually, LENT, partsOfBlock, resized, TEXT } from "../diagrams.ts";

test("a person reads their diagram, opens it, changes it by hand, saves it and takes it out", async (t) => {
  let source = "flowchart TD\n  A --> B\n";
  const mine = await tisty(t, {
    uses: LENT,
    answers: {
      "block.get": () => ({ source, opens: true, language: "mermaid" }),
      "block.update": (said) => {
        source = said.source;
        return null;
      },
      "ui.save": { answer: "done" },
    },
  });

  const inPage = await mine.open("block.html");
  await resized(inPage, 640, 420);
  const block = partsOfBlock(inPage);
  await block.drawn();
  await block.figure.hover();
  await block.buttons.nth(1).click();
  await eventually(() => asked(mine, "block.open").length === 1, "it did not ask to open");

  const opened = await mine.open("window.html");
  await resized(opened, 1000, 700);
  const text = opened.getByLabel(TEXT, { exact: true });
  await text.waitFor();
  const changed = "flowchart TD\n  A --> B\n  B --> C[Ship it]\n";
  await text.fill(changed);
  await eventually(() => argsOf(mine, "block.hold").at(-1)?.source === changed, "not held");
  assert.equal((await mine.ask(opened, "command.run", { command: "save" })).ok, true);
  await eventually(() => source === changed, "not written");
  await eventually(() => argsOf(mine, "block.hold").at(-1)?.source === null, "still held");

  await mine.ask(inPage, "block.changed", { source });
  await eventually(
    async () => ((await block.sheet.locator("svg").textContent()) ?? "").includes("Ship it"),
    "the block shows the old words",
  );
  await block.figure.hover();
  await block.exporting.click();
  await block.rows.filter({ hasText: en.pngLight }).click();
  await eventually(() => asked(mine, "ui.save").length === 1, "nothing was saved");

  const [file] = argsOf<{ kind: string; text: string }>(mine, "ui.save");
  assert.equal(file.kind, "png");
  assert.match(file.text, /Ship it/);
  await eventually(async () => (await block.said.textContent()) === en.exported, "not said");
});
