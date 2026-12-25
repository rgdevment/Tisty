import assert from "node:assert/strict";
import { test } from "node:test";
import { refuses, tisty } from "../../sdk/simulated.mjs";
import { asked, on, pageOf, saidOf, written } from "../diary.ts";

test("a person writes their day, sticks a note, tries again after a failure and captures from outside", async (t) => {
  const kept: unknown[] = [];
  let locked = false;
  const mine = await tisty(t, {
    language: "es",
    answers: {
      "docs.addEntry": (entry) => {
        if (locked) return refuses("locked")();
        kept.push(entry);
        return written();
      },
    },
  });
  const { frame, text, send, stick, trouble } = pageOf(await mine.open("sheet.html"));
  await on(frame, "Windows");
  const emptied = () => frame.locator("textarea:placeholder-shown").waitFor();

  await frame.getByPlaceholder("¿Qué pasó hoy?").pressSequentially("Llovió toda la mañana");
  await send.click();
  await emptied();

  await stick.click();
  await text.pressSequentially("Comprar pan");
  await text.press("Enter");
  await emptied();

  locked = true;
  await text.pressSequentially("Llamé a casa");
  await text.press("Control+Enter");
  await trouble.waitFor();
  assert.equal(await trouble.textContent(), saidOf("locked"));
  assert.equal(await text.inputValue(), "Llamé a casa");

  locked = false;
  await frame.getByRole("button", { name: "Guardar" }).click();
  await emptied();
  assert.equal(await trouble.isHidden(), true);

  const behind = await mine.open("index.html");
  const said = await mine.ask(behind, "capture.keep", { capture: "day", text: "Idea en el bus" });
  assert.equal(said.ok, true);

  assert.deepEqual(kept, [
    { kind: "diary", text: "Llovió toda la mañana" },
    { kind: "diary", text: "Comprar pan", note: true },
    { kind: "diary", text: "Llamé a casa" },
    { kind: "diary", text: "Idea en el bus" },
  ]);
  assert.equal(asked(mine, "ui.open").length, 0);
});
