import assert from "node:assert/strict";
import { test } from "node:test";
import type { TistyMethods } from "tisty-api";
import { eventually, lookIn, refuses, tisty } from "../../sdk/simulated.mjs";
import { task } from "../tasks.ts";

type Tasks = TistyMethods["tasks.list"]["value"];

const plants = task("Water the plants");
const rent = task("Pay the rent", { deadline: "2026-12-31" });
const home = task("Call home");
const tests = task("Run the tests", { owner: "agent" });
const TASKS: Tasks = { items: [plants, rent], next: null };

test("tasks.list answered: the view lists the open tasks, the soonest first", async (t) => {
  const mine = await tisty(t, { answers: { "tasks.list": TASKS } });
  const view = await mine.open("view.html");
  await view.getByText("2 open tasks").waitFor();
  assert.deepEqual(await view.getByRole("listitem").locator("button").allTextContents(), [
    "Pay the rent",
    "Water the plants",
  ]);
});

test("the view tells what waits for the person from what waits for their agents", async (t) => {
  const items = [tests, plants];
  const mine = await tisty(t, { answers: { "tasks.list": { items, next: null } } });
  const view = await mine.open("view.html");
  await view.getByText("2 open tasks").waitFor();
  assert.deepEqual(await view.locator("h2, li button").allTextContents(), [
    "Waiting for you",
    "Water the plants",
    "Waiting for your agents",
    "Run the tests",
  ]);
});

test("tasks.list that goes on is read to its end", async (t) => {
  const mine = await tisty(t, {
    answers: {
      "tasks.list": ({ after }) =>
        after === rent.id ? { items: [home], next: null } : { ...TASKS, next: rent.id },
    },
  });
  const view = await mine.open("view.html");
  await view.getByText("3 open tasks").waitFor();
  assert.deepEqual(
    mine.calls.map(({ args }) => args),
    [{}, { after: rent.id }],
  );
});

test("the view says it is reading, and then that there is nothing", async (t) => {
  const { promise: answered, resolve: answer } = Promise.withResolvers<Tasks>();
  const mine = await tisty(t, { answers: { "tasks.list": () => answered } });
  const view = await mine.open("view.html");
  await view.getByText("Reading your tasks…").waitFor();
  answer({ items: [], next: null });
  await view.getByText("You have no open tasks.").waitFor();
});

test("tasks.list denied: the view shows why, in Tisty's own words", async (t) => {
  const mine = await tisty(t, { without: ["tasks.read"] });
  const view = await mine.open("view.html");
  await view.getByRole("alert").getByText("What Tisty says of denied").waitFor();
});

test("a reading that fails keeps what was read, and trying again mends it", async (t) => {
  let works = true;
  const mine = await tisty(t, {
    answers: { "tasks.list": () => (works ? TASKS : refuses("failed")()) },
  });
  const view = await mine.open("view.html");
  await view.getByText("2 open tasks").waitFor();

  works = false;
  await mine.ask(view, "events.changed", { kind: "tasks", items: [], more: true });
  await view.getByRole("alert").waitFor();
  assert.equal(await view.getByRole("listitem").count(), 2);

  works = true;
  await view.getByRole("button", { name: "Try again" }).click();
  await view.getByRole("alert").waitFor({ state: "detached" });
});

test("a reading that fails again leaves the focus on the button that was pressed, and tells it again", async (t) => {
  const mine = await tisty(t, { answers: { "tasks.list": refuses("failed") } });
  const view = await mine.open("view.html");
  const again = view.getByRole("button", { name: "Try again" });
  await again.click();
  await mine.ask(view, "look.changed", lookIn("es"));
  await view.getByRole("button", { name: "Reintentar" }).waitFor();
  assert.equal(await view.evaluate(() => document.activeElement?.textContent), "Reintentar");

  await view.evaluate(() => {
    const why = document.querySelector("[role=alert]") as Element;
    new MutationObserver(() => document.body.setAttribute("data-told", "")).observe(why, {
      childList: true,
    });
  });
  await view.getByRole("button", { name: "Reintentar" }).press("Enter");
  await view.locator("[data-told]").waitFor();
});

test("the words follow the language Tisty turns to, and nothing is read again", async (t) => {
  const mine = await tisty(t, { answers: { "tasks.list": TASKS } });
  const view = await mine.open("view.html");
  await view.getByText("2 open tasks").waitFor();
  await mine.ask(view, "look.changed", lookIn("fr"));
  await view.getByText("2 tâches ouvertes").waitFor();
  assert.equal(mine.calls.length, 1);
});

test("tasks.create answered: the command adds one task", async (t) => {
  const mine = await tisty(t, { answers: { "tasks.list": TASKS } });
  assert.equal(await mine.command("add-review"), true);
  assert.deepEqual(mine.calls.at(-1), {
    method: "tasks.create",
    args: { title: "Review my open tasks (2)" },
    refused: null,
  });
});

test("tasks.create denied: the command tells Tisty it was not done", async (t) => {
  const mine = await tisty(t, { without: ["tasks.write"] });
  assert.equal(await mine.command("add-review"), false);
  assert.equal(mine.calls.at(-1)?.refused, "denied");
});

test("a command that cannot read the tasks adds none", async (t) => {
  const mine = await tisty(t, { answers: { "tasks.list": refuses("failed") } });
  assert.equal(await mine.command("add-review"), false);
  assert.deepEqual(
    mine.calls.map(({ method }) => method),
    ["tasks.list"],
  );
});

test("ui.open answered: pressing a task opens it, with the keyboard too", async (t) => {
  const mine = await tisty(t, { answers: { "tasks.list": TASKS } });
  const view = await mine.open("view.html");
  await view.getByRole("button", { name: rent.title }).click();
  await view.getByRole("button", { name: plants.title }).press("Enter");
  await eventually(() => mine.asked("ui.open").length === 2, "both tasks are opened");
  assert.deepEqual(
    mine.asked("ui.open").map(({ args }) => args),
    [rent, plants].map(({ id }) => ({ kind: "task", id })),
  );
});

test("ui.open denied: Tisty tells the person, and the list stays as it was", async (t) => {
  const mine = await tisty(t, { without: ["ui.open"], answers: { "tasks.list": TASKS } });
  const view = await mine.open("view.html");
  await view.getByRole("button", { name: rent.title }).click();
  await eventually(() => mine.asked("ui.open")[0]?.refused === "denied", "Tisty says no");
  assert.equal(await view.getByRole("alert").count(), 0);
  assert.equal(await view.getByRole("listitem").count(), 2);
});

test("a task that was not opened says why, and trying again opens that one", async (t) => {
  let works = false;
  const mine = await tisty(t, {
    answers: { "tasks.list": TASKS, "ui.open": () => (works ? null : refuses("failed")()) },
  });
  const view = await mine.open("view.html");
  await view.getByRole("button", { name: rent.title }).click();
  await view.getByRole("alert").getByText("What Tisty says of failed").waitFor();
  assert.equal(await view.getByRole("listitem").count(), 2);

  works = true;
  await view.getByRole("button", { name: "Try again" }).click();
  await view.getByRole("alert").waitFor({ state: "detached" });
  assert.deepEqual(
    mine.asked("ui.open").map(({ args }) => args),
    [rent, rent].map(({ id }) => ({ kind: "task", id })),
  );
});

test("a reading under way leaves on screen why a task was not opened", async (t) => {
  let reading: Promise<Tasks> | Tasks = TASKS;
  const mine = await tisty(t, {
    answers: { "tasks.list": () => reading, "ui.open": refuses("failed") },
  });
  const view = await mine.open("view.html");
  await view.getByText("2 open tasks").waitFor();

  const { promise, resolve: answer } = Promise.withResolvers<Tasks>();
  reading = promise;
  await mine.ask(view, "events.changed", { kind: "tasks", items: [], more: true });
  await view.getByRole("button", { name: rent.title }).click();
  await view.getByRole("alert").waitFor();
  answer({ items: [plants, rent, home], next: null });
  await view.getByText("3 open tasks").waitFor();
  assert.equal(await view.getByRole("alert").count(), 1);
});

test("an overdue task says so in words, and one that is not says only its day", async (t) => {
  const items = [task("Old", { deadline: "2020-01-02" }), task("New", { deadline: "2999-01-02" })];
  const mine = await tisty(t, { answers: { "tasks.list": { items, next: null } } });
  const view = await mine.open("view.html");
  await view.getByText("2 open tasks").waitFor();
  assert.deepEqual(await view.locator("time").allTextContents(), [
    "Overdue · Jan 2, 2020",
    "Jan 2, 2999",
  ]);
});

test("reading again keeps the focus on the task it was on, though it moves", async (t) => {
  let items = [rent, plants];
  const mine = await tisty(t, { answers: { "tasks.list": () => ({ items, next: null }) } });
  const view = await mine.open("view.html");
  await view.getByRole("button", { name: rent.title }).focus();
  items = [plants, { ...rent, title: "Rent, at last" }, task("Before", { deadline: "2026-01-01" })];
  await mine.ask(view, "events.changed", { kind: "tasks", items: [], more: true });
  await view.getByText("3 open tasks").waitFor();
  assert.equal(await view.evaluate(() => document.activeElement?.textContent), "Rent, at last");
});

test("without events.hear, the list is read again when the page is shown", async (t) => {
  let items = [rent];
  const mine = await tisty(t, {
    without: ["events.hear"],
    answers: { "tasks.list": () => ({ items, next: null }) },
  });
  const view = await mine.open("view.html");
  await view.getByText("1 open task").waitFor();
  items = [rent, plants];
  await view.evaluate(() => document.dispatchEvent(new Event("visibilitychange")));
  await view.getByText("2 open tasks").waitFor();
});
