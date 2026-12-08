// The real window, driven by WebDriver on a store of its own: the person's Tisty is never touched.
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, afterEach, before, describe, it } from "node:test";
import { profile, starting } from "./session.mjs";

const SLOW = 20_000;
const home = profile();
let app;

const byId = (id) => app.browser.$(`[data-testid="${id}"]`);
const pressed = async (id) => {
  const one = await byId(id);
  await one.waitForClickable({ timeout: SLOW });
  await one.click();
};
const typed = async (id, text) => {
  const one = await byId(id);
  await one.waitForClickable({ timeout: SLOW });
  await one.click();
  await app.browser.keys([...text, "Enter"]);
};
const shown = () => app.browser.execute(() => document.body.innerText);
const seen = (text) =>
  app.browser.waitUntil(async () => (await shown()).includes(text), {
    timeout: SLOW,
    timeoutMsg: `the window never showed "${text}"`,
  });
const gone = (text) =>
  app.browser.waitUntil(async () => !(await shown()).includes(text), {
    timeout: SLOW,
    timeoutMsg: `the window still shows "${text}"`,
  });
const sheet = async () => {
  const frame = await app.browser.$("iframe");
  await app.browser.switchFrame(frame);
  const words = await app.browser.execute(() => document.body.innerText);
  await app.browser.switchFrame(null);
  return words;
};
const written = (text) =>
  app.browser.waitUntil(async () => (await sheet().catch(() => "")).includes(text), {
    timeout: SLOW,
    timeoutMsg: `the document never held "${text}"`,
  });
const open = async () => {
  app = await starting(home.env, home.home);
};
const close = async () => {
  await app?.stop();
  app = undefined;
  home.keep();
};

describe("the desktop app, as a person uses it", { concurrency: false }, () => {
  before(open);
  afterEach(async (test) => {
    const into = process.env.TVM_OUT ?? process.env.E2E_SHOTS;
    if (test.passed || !into || !app) return;
    await app.browser.saveScreenshot(join(into, `${test.name.replaceAll(" ", "-")}.png`)).catch(() => {});
  });
  after(async () => {
    await close();
    home.drop();
  });

  it("starts, welcomes a first run and shows the list", async () => {
    await pressed("welcome-tongue-es");
    await pressed("welcome-alone");
    await pressed("welcome-not-now");
    await pressed("welcome-agents-no");
    await pressed("nav-tasks");
    await (await byId("capture")).waitForDisplayed({ timeout: SLOW });
    await seen("Tareas");
  });

  it("creates a task with a title and a step", async () => {
    await typed("capture", "Comprar leche");
    await seen("Comprar leche");
    await (await app.browser.$$('//*[text()="Comprar leche"]'))[0].click();
    await typed("part-add", "Sacar el carton");
    await seen("Sacar el carton");
  });

  it("ticks the step and closes the task", async () => {
    // A task read in layers lists its part twice, beside the card and in its body: either closes it.
    const part = (await app.browser.$$('[data-testid="part-done"]'))[0];
    await part.waitForClickable({ timeout: SLOW });
    await part.click();
    await pressed("task-done");
    await seen("Comprar leche · queda en el archivo");
  });

  it("creates a document and writes in it", async () => {
    await app.browser.keys(["Control", "n"]);
    await (await app.browser.$("iframe")).waitForDisplayed({ timeout: SLOW });
    await app.browser.pause(2000);
    await app.browser.keys([..."Notas de prueba", "Enter", ..."Primer parrafo escrito"]);
    await written("Notas de prueba");
    await written("Primer parrafo escrito");
    await app.browser.pause(2500);
  });

  it("keeps everything after closing the app and opening it again", async () => {
    await pressed("nav-tasks");
    await typed("capture", "Llamar al banco");
    await seen("Llamar al banco");
    await app.browser.pause(1500);
    await close();
    await open();
    await seen("Llamar al banco");
    await pressed("nav-tasks");
    await app.browser.keys(["Control", "k"]);
    await app.browser.pause(500);
    await app.browser.keys([..."Notas de prueba"]);
    await seen("en el título");
    await (await app.browser.$$('//*[text()="Notas de prueba"]')).at(-1).click();
    await written("Primer parrafo escrito");
  });

  it("changes the language to English and shows English text", async () => {
    await pressed("nav-keeping");
    await (await app.browser.$("#settings-tab-window")).click();
    const tongue = await byId("settings-tongue");
    await tongue.waitForDisplayed({ timeout: SLOW });
    await tongue.selectByAttribute("value", "en");
    await seen("Look and window");
    await gone("Aspecto y ventana");
    assert.match(await shown(), /Language/);
  });
});
