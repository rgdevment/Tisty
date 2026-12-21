import assert from "node:assert/strict";
import { test } from "node:test";
import { tisty } from "../../tisty/simulated.mjs";

test("a person sees their tasks, runs the command and finds the new one", async (t) => {
  const tasks = ["Call home", "Water the plants"].map((title) => ({
    id: title,
    title,
    done: false,
    list: null,
  }));
  const mine = await tisty(t, {
    language: "es",
    answers: {
      "tasks.list": () => ({ items: tasks, next: null }),
      "tasks.create": ({ title }: { title: string }) => {
        tasks.push({ id: title, title, done: false, list: null });
        return { id: title };
      },
    },
  });

  const before = await mine.open("view.html");
  await before.getByText("Tareas abiertas: 2").waitFor();
  assert.equal(await mine.command("add-review"), true);

  const after = await mine.open("view.html");
  await after.getByText("Tareas abiertas: 3").waitFor();
  assert.deepEqual(await after.getByRole("listitem").allTextContents(), [
    "Call home",
    "Revisar mis tareas abiertas (2)",
    "Water the plants",
  ]);
});
