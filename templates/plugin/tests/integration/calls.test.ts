import assert from "node:assert/strict";
import { test } from "node:test";
import { refuses, tisty } from "../../tisty/simulated.mjs";

const plants = { id: "1", title: "Water the plants", closed: false, list: null };
const rent = { id: "2", title: "Pay the rent", closed: true, list: null };
const home = { id: "3", title: "Call home", closed: false, list: null };
const TASKS = { items: [plants, rent], next: null };

test("tasks.list answered: the view lists the open tasks", async (t) => {
  const mine = await tisty(t, { answers: { "tasks.list": TASKS } });
  const view = await mine.open("view.html");
  await view.getByText("Open tasks: 1").waitFor();
  assert.deepEqual(await view.getByRole("listitem").allTextContents(), ["Water the plants"]);
});

test("tasks.list that goes on is read to its end", async (t) => {
  const mine = await tisty(t, {
    answers: {
      "tasks.list": ({ after }: { after?: string }) =>
        after === rent.id
          ? { items: [home], next: null }
          : { items: [plants, rent], next: rent.id },
    },
  });
  const view = await mine.open("view.html");
  await view.getByText("Open tasks: 2").waitFor();
  assert.deepEqual(
    mine.calls.map(({ args }) => args),
    [{}, { after: "2" }],
  );
});

test("tasks.list denied: the view says why it is empty", async (t) => {
  const mine = await tisty(t, { without: ["tasks.read"] });
  const view = await mine.open("view.html");
  await view.getByText("Tisty did not let this view read your tasks.").waitFor();
});

test("tasks.create answered: the command adds one task", async (t) => {
  const mine = await tisty(t, { answers: { "tasks.list": TASKS } });
  assert.equal(await mine.command("add-review"), true);
  assert.deepEqual(mine.calls.at(-1), {
    method: "tasks.create",
    args: { title: "Review my open tasks (1)" },
    refused: null,
  });
});

test("tasks.create denied: the command tells Tisty it was not done", async (t) => {
  const mine = await tisty(t, { without: ["tasks.write"] });
  assert.equal(await mine.command("add-review"), false);
  assert.equal(mine.calls.at(-1)?.refused, "denied");
});

test("tasks.list that fails for another reason adds no task", async (t) => {
  const mine = await tisty(t, { answers: { "tasks.list": refuses("busy") } });
  assert.equal(await mine.command("add-review"), false);
  assert.deepEqual(
    mine.calls.map(({ method }) => method),
    ["tasks.list"],
  );
});
