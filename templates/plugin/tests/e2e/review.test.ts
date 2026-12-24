import assert from "node:assert/strict";
import { test } from "node:test";
import { tisty } from "../../sdk/simulated.mjs";
import { task } from "../tasks.ts";

test("a person sees their tasks, runs the command and the new one shows up by itself", async (t) => {
  const tasks = [
    task("Correr las pruebas", { owner: "agent" }),
    task("Llamar a casa"),
    task("Pagar el arriendo", { deadline: "2026-12-31" }),
  ];
  const mine = await tisty(t, {
    language: "es",
    answers: {
      "tasks.list": () => ({ items: tasks, next: null }),
      "tasks.create": ({ title }) => {
        const made = task(title);
        tasks.push(made);
        return { id: made.id, created: true };
      },
    },
  });

  const view = await mine.open("view.html");
  await view.getByText("3 tareas abiertas").waitFor();

  assert.equal(await mine.command("add-review"), true);
  await mine.ask(view, "events.changed", { kind: "tasks", items: [], more: true });

  await view.getByText("4 tareas abiertas").waitFor();
  assert.deepEqual(await view.getByRole("listitem").locator("button").allTextContents(), [
    "Pagar el arriendo",
    "Llamar a casa",
    "Revisar mis tareas abiertas (3)",
    "Correr las pruebas",
  ]);
});
