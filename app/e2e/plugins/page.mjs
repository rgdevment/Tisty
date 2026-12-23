// The page the plugin of these cases shows for its own kind of document, and the ways in and out of it.
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { agentOn, envOf } from "../agent.mjs";
import { keyed, pressed, SLOW, seen, welcomed } from "../session.mjs";
import { installed } from "./installed.mjs";

export const PAGE = "Pagina del complemento";
export const PAGE_BODY = `---\nkind: leaving-words/page\n---\n\n# ${PAGE}\n\nAl principio.\n`;
export const LINES = Array.from({ length: 30 }, (_, at) => `linea ${at + 1}.`);

// A page let go stays out of sight until its last writes land, so the one on screen is told from it.
export const SHEET = 'iframe[aria-label="Leaving words"]:not([aria-hidden="true"] *)';

export const found = async (browser, title) => {
  await browser.keys(["Control", "k"]);
  await browser.pause(500);
  await browser.keys(["Control", "a"]);
  await keyed(browser, title, 0);
  await seen(browser, "en el título");
  await (await browser.$$(`//*[text()="${title}"]`)).at(-1).click();
};

export const inPluginSheet = async (browser, work) => {
  const frame = await browser.$(SHEET);
  await frame.waitForExist({ timeout: SLOW, timeoutMsg: "the plugin's page never showed its document" });
  await browser.switchFrame(frame);
  try {
    await browser.waitUntil(() => browser.execute(() => document.documentElement.dataset.ready === "yes"), {
      timeout: SLOW,
      timeoutMsg: "the plugin's page never read its document",
    });
    return await work();
  } finally {
    await browser.switchFrame(null);
  }
};

export const linesAsked = (browser) => inPluginSheet(browser, () => browser.execute(() => document.getElementById("add").click()));

// The plugin's page on screen, in a Tisty whose own button quits instead of hiding it.
export const quitting = async (run) => {
  await run.open();
  await welcomed(run.browser);
  const agent = agentOn(envOf(run.home));
  await agent.started();
  await agent.call("doc_create", { body: PAGE_BODY });
  agent.stop();
  await run.close();
  installed(run.home, "leaving");
  const toml = join(run.home, "config", "sandboxes", "e2e", "config.toml");
  writeFileSync(toml, `on_close = "quit"\n${readFileSync(toml, "utf8").replace(/^on_close.*\n/m, "")}`);
  await run.open();
  await seen(run.browser, "Tareas");
  await pressed(run.browser, "nav-tasks");
  await found(run.browser, PAGE);
};

// Pressed a moment later, so the driver has its answer before the window goes.
export const shut = (browser) =>
  browser.execute(() => {
    const button = [...document.querySelectorAll('button[aria-label="Cerrar"]')].find((one) => one.getClientRects().length > 0);
    setTimeout(() => button.click(), 100);
  });
