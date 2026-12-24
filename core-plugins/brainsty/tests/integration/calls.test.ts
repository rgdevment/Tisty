import assert from "node:assert/strict";
import { test } from "node:test";
import { refuses } from "../../sdk/simulated.mjs";
import { asked, eventually, filled, MAP, opened, settled, TRIP, words } from "../brain.ts";

const LEGEND = "tisty.brainstyLegend";

test("links.getNetwork answered: the network is counted and drawn", async (t) => {
  const view = await opened(t);
  await settled(view);
  const { nodes, edges } = TRIP;
  await view.frame.getByText(`${nodes.length} nodes · ${edges.length} connections`).waitFor();
  await view.frame.getByText("1,200 nodes and 34 connections left out").waitFor();
  assert.deepEqual(asked(view.mine, "links.getNetwork"), [
    { method: "links.getNetwork", args: {}, refused: null },
  ]);
});

test("links.getNetwork denied: the view says why, and draws nothing", async (t) => {
  const { frame, graph } = await opened(t, { without: ["links.read"] });
  await frame.getByRole("alert").waitFor();
  assert.match((await frame.getByRole("alert").textContent()) ?? "", /What Tisty says of denied/);
  assert.equal(await graph.count(), 0);
});

test("links.getNetwork that failed: the button reads it again, and the network is drawn", async (t) => {
  let asks = 0;
  const view = await opened(t, {
    answers: {
      "links.getNetwork": () => {
        asks += 1;
        return asks > 2 ? TRIP : refuses("failed")();
      },
    },
  });
  const again = view.frame.getByRole("button", { name: words.brainstyRetry });
  await again.click();
  await eventually(() => asked(view.mine, "links.getNetwork").length === 2, "it is read again");
  await view.frame.getByRole("alert").waitFor();
  await again.click();
  await settled(view);
  assert.equal(await view.frame.getByRole("alert").count(), 0);
});

test("a Tisty that is still building it, or has nothing, says so", async (t) => {
  const early = await opened(t, { answers: { "links.getNetwork": null } });
  await early.frame.getByText(words.brainstyNotYet).waitFor();
  const none = { ...TRIP, nodes: [], edges: [], guessed: [] };
  const empty = await opened(t, { answers: { "links.getNetwork": none } });
  await empty.frame.getByText(words.brainstyEmpty).waitFor();
});

test("links.getCard answered: the card tells the document", async (t) => {
  const view = await opened(t);
  await view.find("Notes");
  await view.card.getByText("2.4 kB · 380 words").waitFor();
  assert.equal(await view.card.locator(".pointers li").count(), 7);
  assert.equal(
    await view.card.locator(".pointers .more").textContent(),
    filled(words.brainstyLegendMore, "2"),
  );
});

test("links.getCard refused: the card says why, over what the network knows", async (t) => {
  const view = await opened(t, { answers: { "links.getCard": refuses("denied") } });
  await view.find("Notes");
  await view.card.getByRole("alert").waitFor();
  assert.equal(await view.card.locator("dl").count(), 0);
  assert.equal(await view.card.locator("h2").textContent(), "Notes");
});

test("links.getFile and links.getPreview answered: the card shows the file", async (t) => {
  const view = await opened(t);
  await view.find("map-1a");
  await view.card.locator("img").waitFor();
  await view.card.getByText("Image · PNG").waitFor();
  assert.deepEqual(asked(view.mine, "links.getFile")[0].args, { id: MAP });
});

test("links.getFile refused: the card says why, and nothing of a file that is not there", async (t) => {
  const denied = await opened(t, { answers: { "links.getFile": refuses("denied") } });
  await denied.find("map-1a");
  await denied.card.getByRole("alert").waitFor();
  const view = await opened(t, { answers: { "links.getFile": refuses("missing") } });
  await view.find("map-1a");
  await eventually(() => asked(view.mine, "links.getFile").length > 0, "the file is asked");
  assert.equal(await view.card.locator("img, dl, [role=alert]").count(), 0);
});

test("links.getPreview refused: the card keeps the glyph of its kind", async (t) => {
  const view = await opened(t, { answers: { "links.getPreview": refuses("denied") } });
  await view.find("map-1a");
  await view.card.locator(".picture svg").waitFor();
  assert.equal(await view.card.locator("img").count(), 0);
});

test("ui.open answered: a task, a document, a file and its folder are asked for", async (t) => {
  const view = await opened(t);
  for (const name of ["Buy bread", "Notes", "map-1a"]) {
    await view.find(name);
    await view.press(words.brainstyOpen, "aside");
  }
  await view.press(words.brainstyShowInFolder, "aside");
  await eventually(() => asked(view.mine, "ui.open").length === 4, "the four are asked");
  assert.deepEqual(
    asked(view.mine, "ui.open").map((one) => one.args),
    [
      { kind: "task", id: "01A" },
      { kind: "doc", id: "notes.md" },
      { kind: "file", id: MAP },
      { kind: "file", id: MAP, inFolder: true },
    ],
  );
  assert.equal(await view.card.getByRole("alert").count(), 0);
});

test("ui.open denied: the card of a file says it was not opened", async (t) => {
  const view = await opened(t, { without: ["ui.open"] });
  await view.find("map-1a");
  await view.press(words.brainstyOpen, "aside");
  await view.card.getByRole("alert").waitFor();
  assert.equal(asked(view.mine, "ui.open").at(-1)?.refused, "denied");
});

test("ui.copy answered: the card says the link was copied", async (t) => {
  const view = await opened(t);
  await view.find("Buy bread");
  await view.press(words.copyLink, "aside");
  await view.card.getByText(words.linkCopied).waitFor();
  assert.deepEqual(asked(view.mine, "ui.copy")[0].args, { task: "01A" });
});

test("ui.copy denied: the card says why, and never that it was copied", async (t) => {
  const view = await opened(t, { without: ["ui.copy"] });
  await view.find("Notes");
  await view.press(words.copyLink, "aside");
  await view.card.getByRole("alert").waitFor();
  assert.equal(await view.card.getByText(words.linkCopied).count(), 0);
});

test("the store answered: what the person left is there, and each change is kept", async (t) => {
  const view = await opened(t, { left: { [LEGEND]: "open" } });
  await settled(view);
  const legend = view.frame.getByRole("button", { name: words.brainstyLegend });
  assert.equal(await legend.getAttribute("aria-expanded"), "true");
  await legend.click();
  await legend.click();
  await eventually(() => asked(view.mine, "store.set").length > 0, "it is kept open");
  assert.deepEqual(asked(view.mine, "store.delete")[0].args, { key: LEGEND });
  assert.deepEqual(asked(view.mine, "store.set")[0].args, { key: LEGEND, value: "open" });
});

test("the store denied: the view starts as new, and still obeys", async (t) => {
  const view = await opened(t, { without: ["store.own"] });
  await settled(view);
  const legend = view.frame.getByRole("button", { name: words.brainstyLegend });
  assert.equal(await legend.getAttribute("aria-expanded"), "false");
  await legend.click();
  assert.equal(await legend.getAttribute("aria-expanded"), "true");
  await legend.click();
  await eventually(() => asked(view.mine, "store.delete").length > 0, "both are asked");
});

test("a choice Tisty does not give back leaves the view as new", async (t) => {
  const view = await opened(t, {
    left: { [LEGEND]: "open" },
    answers: { "store.get": refuses("denied") },
  });
  await settled(view);
  const legend = view.frame.getByRole("button", { name: words.brainstyLegend });
  assert.equal(await legend.getAttribute("aria-expanded"), "false");
});

for (const [how, without] of [
  ["answered", []],
  ["denied", ["ui.views"]],
] as const) {
  test(`ui.leave ${how}: Escape with nothing to let go of asks for it, and the view stays`, async (t) => {
    const view = await opened(t, { without: [...without] });
    await settled(view);
    await view.graph.press("Escape");
    await eventually(() => asked(view.mine, "ui.leave").length === 1, "it is asked");
    assert.equal(asked(view.mine, "ui.leave")[0].refused, without.length > 0 ? "denied" : null);
    assert.equal(await view.graph.count(), 1);
  });
}
