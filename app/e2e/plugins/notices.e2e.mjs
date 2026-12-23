// The notices of a document whose last words are still being written, and of closing meanwhile, in each language.
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { after, before, describe, it } from "node:test";
import { agentOn, envOf } from "../agent.mjs";
import { byId, driving, keyed, pressed, SLOW, welcomed } from "../session.mjs";
import { installed } from "./installed.mjs";
import { slowed } from "./slow.mjs";

const run = driving("plugin-notices");
const PAGE = "Pagina del complemento";
const SHEET = 'iframe[aria-label="Leaving words"]:not([aria-hidden="true"] *)';
const LANG = process.env.LANG_IS ?? "es";
const shot = (name) => run.browser.saveScreenshot(join(process.env.E2E_SHOTS, `${LANG}-${name}.png`));
const said = () =>
  run.browser.execute(() =>
    [...document.querySelectorAll('[role="status"],[role="dialog"],[role="alertdialog"]')]
      .filter((one) => one.getClientRects().length)
      .map((one) => one.innerText.trim())
      .filter(Boolean)
      .join(" | "),
  );
const found = async () => {
  await run.browser.keys(["Control", "k"]);
  await run.browser.pause(500);
  await run.browser.keys(["Control", "a"]);
  await keyed(run.browser, PAGE, 0);
  await run.browser.pause(1500);
  await (await run.browser.$$(`//*[text()="${PAGE}"]`)).at(-1).click();
};

describe(`the notices in ${LANG}`, { concurrency: false }, () => {
  before(async () => {
    await run.open();
    await welcomed(run.browser);
    const agent = agentOn(envOf(run.home));
    await agent.started();
    await agent.call("doc_create", { body: `---\nkind: leaving-words/page\n---\n\n# ${PAGE}\n\nAl principio.\n` });
    agent.stop();
    await run.close();
    installed(run.home, "leaving");
    const toml = join(run.home, "config", "sandboxes", "e2e", "config.toml");
    const was = readFileSync(toml, "utf8").replace(/^(on_close|locale).*\n/gm, "");
    writeFileSync(toml, `on_close = "quit"\nlocale = "${LANG}"\n${was}`);
    await run.open();
    await (await byId(run.browser, "nav-tasks")).waitForDisplayed({ timeout: SLOW });
  });
  after(run.done);

  it("are shown", async () => {
    await pressed(run.browser, "nav-tasks");
    await found();
    const frame = await run.browser.$(SHEET);
    await frame.waitForExist({ timeout: SLOW });
    await slowed(run.browser, 6000);
    await run.browser.switchFrame(frame);
    await run.browser.waitUntil(() => run.browser.execute(() => document.documentElement.dataset.ready === "yes"), { timeout: SLOW });
    await run.browser.execute(() => document.getElementById("add").click());
    await run.browser.switchFrame(null);
    await pressed(run.browser, "nav-tasks");
    await found();
    await run.browser.pause(3000);
    console.log(`# saving: ${await said()}`);
    await shot("1-saving");
    await run.browser.pause(29_000);
    console.log(`# asks: ${await said()}`);
    await shot("2-asks");
    await run.browser.execute(() => {
      const shut = [...document.querySelectorAll("button[aria-label]")].find((one) => ["Cerrar", "Close", "Fermer"].includes(one.ariaLabel) && one.getClientRects().length > 0);
      shut.click();
    });
    await run.browser.pause(32_000);
    console.log(`# closing: ${await said()}`);
    await shot("3-closing");
  });
});
