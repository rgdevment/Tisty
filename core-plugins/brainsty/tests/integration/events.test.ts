import assert from "node:assert/strict";
import { test } from "node:test";
import { eventually } from "../../sdk/simulated.mjs";
import { opened, settled, TRIP, words } from "../brain.ts";

const FOLDER = { id: "trip", name: "The trip", color: "teal", icon: null, parent: null };
const LIST = { id: "home", name: "Home", color: "orange", archived: false };
const changed = (kind: "docs" | "tasks") => ({ kind, items: [], more: true }) as const;

test("a folder and a list painted or named again show at once, and nothing is laid out again", async (t) => {
  let [folder, list] = [FOLDER, LIST];
  const view = await opened(t, {
    left: { "tisty.brainstyLegend": "open" },
    answers: {
      "docs.listFolders": () => ({ items: [folder], next: null }),
      "tasks.listLists": () => ({ items: [list], next: null }),
    },
  });
  await settled(view);
  const legend = view.frame.locator(".legend");
  await legend.getByText(FOLDER.name).waitFor();
  folder = { ...FOLDER, name: "The long trip" };
  list = { ...LIST, name: "The house", color: "blue" };
  await view.mine.ask(view.frame, "events.changed", changed("docs"));
  await view.mine.ask(view.frame, "events.changed", changed("tasks"));
  await legend.getByText("The long trip").waitFor();
  await legend.getByText("The house").waitFor();
  assert.equal(await legend.getByText(FOLDER.name, { exact: true }).count(), 0);
  assert.equal(view.mine.asked("docs.listFolders").length, 1, "both are read once");
  assert.equal(view.mine.asked("links.getNetwork").length, 1);
});

for (const [method, permission] of [
  ["docs.listFolders", "docs.read"],
  ["tasks.listLists", "tasks.read"],
] as const)
  test(`${method} denied: the network stays as it was`, async (t) => {
    const view = await opened(t, {
      without: [permission],
      left: { "tisty.brainstyLegend": "open" },
    });
    await settled(view);
    await view.mine.ask(view.frame, "events.changed", changed("docs"));
    await eventually(
      () => view.mine.asked(method)[0]?.refused === "denied",
      `${method} is refused`,
    );
    await view.frame.locator(".legend").getByText(FOLDER.name).waitFor();
    assert.equal(await view.frame.getByRole("alert").count(), 0);
    await view.frame.getByText(`${TRIP.nodes.length} nodes`).waitFor();
  });

test("why nodes were left out is told in the legend, out of Tisty's strip", async (t) => {
  const view = await opened(t, { left: { "tisty.brainstyLegend": "open" } });
  await settled(view);
  await view.frame.locator(".legend").getByText(words.brainstyLeftOutWhy).waitFor();
});

test("without the permission to hear, the network is drawn just the same", async (t) => {
  const view = await opened(t, { without: ["events.hear"] });
  await settled(view);
  assert.equal(await view.frame.getByRole("alert").count(), 0);
  assert.deepEqual(view.mine.asked("docs.listFolders"), []);
});
