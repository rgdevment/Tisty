import assert from "node:assert/strict";
import { test } from "node:test";
import { lookIn } from "../../sdk/simulated.mjs";
import { es } from "../../src/words/es.ts";
import { asked, eventually, opened, settled, words } from "../brain.ts";

test("a person walks the network with the keys alone, and goes back", async (t) => {
  const view = await opened(t);
  await settled(view);
  await view.graph.press("ArrowRight");
  await view.card.waitFor();
  const first = await view.card.locator("h2").textContent();
  await eventually(async () => {
    await view.graph.press("ArrowRight");
    await view.graph.press("ArrowDown");
    return (await view.card.locator("h2").textContent()) !== first;
  }, "the arrows go to another node");
  await view.graph.press("Enter");
  await eventually(() => asked(view.mine, "ui.open").length > 0, "Enter opens it");

  await view.graph.press("/");
  assert.ok(await view.finder.evaluate((one) => one === document.activeElement));
  await view.finder.pressSequentially("zzz");
  await view.frame.getByText(words.brainstyNothingFound).waitFor();
  await view.finder.press("Escape");
  assert.equal(await view.finder.inputValue(), "");
  assert.ok(await view.graph.evaluate((one) => one === document.activeElement));
  await view.graph.press("Escape");
  assert.equal(await view.card.count(), 0);
  assert.equal(asked(view.mine, "ui.leave").length, 0);
  await view.graph.press("Escape");
  await eventually(() => asked(view.mine, "ui.leave").length === 1, "it leaves");
});

test("what is being written stays while the view is drawn again around it", async (t) => {
  let tell = () => {};
  const read = new Promise<void>((done) => {
    tell = done;
  });
  const view = await opened(t, {
    answers: { "links.getCard": () => read.then(() => null) },
  });
  await settled(view);
  await view.find("Notes");
  await view.finder.focus();
  await view.finder.pressSequentially("bred");
  const at = (from: number) =>
    view.finder.evaluate((one, to) => (one as HTMLInputElement).setSelectionRange(to, to), from);
  await at(3);

  tell();
  await view.mine.ask(view.frame, "look.changed", { ...lookIn("es"), dark: true });
  await view.frame.getByText(es.brainstyLegend).waitFor();
  await view.finder.pressSequentially("a");

  assert.equal(await view.finder.inputValue(), "bread");
  assert.ok(await view.finder.evaluate((one) => one === document.activeElement));
  assert.equal(await view.finder.evaluate((one) => (one as HTMLInputElement).selectionStart), 4);
});

test("the keys of the window are left to it, wherever the focus is", async (t) => {
  const view = await opened(t);
  await settled(view);
  await view.frame.evaluate(() => {
    window.addEventListener("keydown", (event) => {
      if (event.key === "k") document.body.dataset.left = String(!event.defaultPrevented);
    });
  });
  for (const place of [view.finder, view.graph]) {
    await view.frame.evaluate(() => delete document.body.dataset.left);
    await place.press("Control+k");
    assert.equal(await view.frame.locator("body").getAttribute("data-left"), "true");
  }
});

test("the filters hide, keep the focus where it is and show everything again", async (t) => {
  const view = await opened(t);
  await view.find("Buy bread");
  await view.press(words.brainstyFilters);
  const docs = view.frame.getByRole("button", { name: words.brainstyKind_doc, exact: true });
  await docs.focus();
  await docs.press("Enter");
  assert.equal(await docs.getAttribute("aria-pressed"), "false");
  assert.ok(await docs.evaluate((one) => one === document.activeElement));

  await view.press(words.brainstyStanding_done);
  await view.press(words.brainstyPeriod_0);
  await view.press(words.brainstyShowAgents);
  await view.press(words.brainstyAlike, "fieldset");
  await view.press(words.brainstyAlike, "fieldset");
  const tag = view.frame.locator("select");
  await tag.selectOption("2");
  await tag.focus();
  await view.mine.ask(view.frame, "look.changed", lookIn("en"));
  assert.equal(await tag.inputValue(), "2");
  assert.ok(await tag.evaluate((one) => one === document.activeElement));

  await view.press(words.brainstyKind_task);
  assert.equal(await view.card.count(), 0);
  await view.press(words.brainstyEverything);
  assert.equal(await docs.getAttribute("aria-pressed"), "true");
  assert.equal(await tag.inputValue(), "");
});

test("the card leads to what points at it and to what is alike", async (t) => {
  const view = await opened(t);
  await view.find("Notes");
  await view.press("Buy bread", "aside");
  await view.card.getByText(words.brainstyFactDeadline).waitFor();
  assert.equal(await view.card.locator("h2").textContent(), "Buy bread");
  await view.press(words.brainstyLinkAsk, "aside");
  await view.card.getByText(words.brainstyLinkWhat).waitFor();
  await view.press("Buy milk", "aside");
  assert.equal(await view.card.locator("h2").textContent(), "Buy milk");
  await view.press(words.brainstyClosePreview);
  assert.equal(await view.card.count(), 0);
});

test("the network turns, moves and comes close under the hand", async (t) => {
  const view = await opened(t, { left: { "tisty.brainstyLegend": "open" } });
  await settled(view);
  const { page, box } = { page: view.frame.page(), box: await view.graph.boundingBox() };
  assert.ok(box);
  const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
  await page.mouse.move(x, y);
  await page.mouse.down({ button: "right" });
  await page.mouse.move(x + 60, y + 30, { steps: 4 });
  await page.mouse.up({ button: "right" });
  for (let near = 0; near < 8; near += 1) {
    await page.mouse.wheel(0, -400);
    await page.waitForTimeout(80);
  }
  await page.mouse.down();
  await page.mouse.move(x - 40, y, { steps: 4 });
  await page.mouse.up();

  await view.graph.press("Control+Shift+M");
  await view.frame.locator(".cost").waitFor();
  for (const name of [words.brainstyTravellers, words.brainstyTurning]) {
    const turn = view.frame.getByRole("switch", { name });
    await turn.click();
    assert.equal(await turn.getAttribute("aria-checked"), "false");
  }
  await page.setViewportSize({ width: 620, height: 500 });
  await view.mine.ask(view.frame, "look.changed", { ...lookIn("en"), dark: true });
  await page.waitForTimeout(300);
  assert.ok(await view.graph.locator("canvas").count());
});

test("the picture of a file shows near up and goes as the view moves away", async (t) => {
  const view = await opened(t, {
    left: { "tisty.brainstySpin": "off", "tisty.brainstyTravellers": "off" },
  });
  await settled(view);
  await view.find("map-1a");
  const box = await view.graph.boundingBox();
  assert.ok(box);
  const page = view.frame.page();
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  const picture = view.graph.locator("img");
  // Going to it comes near enough for its picture.
  await eventually(() => picture.isVisible(), "the picture shows");
  await eventually(async () => {
    await page.mouse.wheel(0, 300);
    return !(await picture.isVisible());
  }, "the picture goes");
});

test("the card keeps its picture while the person writes", async (t) => {
  const view = await opened(t);
  await view.find("map-1a");
  const picture = view.card.locator("img");
  await picture.waitFor();
  await picture.evaluate((one) => {
    one.dataset.same = "yes";
  });
  await view.finder.pressSequentially("bre");
  assert.equal(await picture.getAttribute("data-same"), "yes");
});
