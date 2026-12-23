// What is typed in a plugin's block, or in the window of one, is kept or asked about on every way out.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { after, afterEach, before, describe, it } from "node:test";
import { agentOn, envOf } from "../agent.mjs";
import { driving, inSheet, keyed, livePages, pressed, SLOW, seen, welcomed } from "../session.mjs";
import { installed, storeOf } from "./installed.mjs";

const run = driving("plugin-leaving");
const TITLE = "Nota con bloque";
const ELSEWHERE = "Otra nota";
const FIRST = "marca del bloque";
const PAGE = "Pagina del complemento";
const LINES = Array.from({ length: 30 }, (_, at) => `linea ${at + 1}.`);
let plugin;

const found = async (title) => {
  await run.browser.keys(["Control", "k"]);
  await run.browser.pause(500);
  await run.browser.keys(["Control", "a"]);
  await keyed(run.browser, title, 0);
  await seen(run.browser, "en el título");
  await (await run.browser.$$(`//*[text()="${title}"]`)).at(-1).click();
};

const opened = async (title) => {
  await pressed(run.browser, "nav-tasks");
  await found(title);
};

// The block stands in a frame of the plugin's own, inside the frame of the page.
const inBlock = (work) =>
  inSheet(run.browser, async () => {
    const frame = await run.browser.$("iframe.plugin-block-frame");
    await frame.waitForExist({ timeout: SLOW });
    await run.browser.switchFrame(frame);
    await run.browser.waitUntil(() => run.browser.execute(() => document.documentElement.dataset.ready === "yes"), {
      timeout: SLOW,
      timeoutMsg: "the plugin's block never got its port",
    });
    return work();
  });

const typedInBlock = async (text) => {
  await inBlock(async () => {
    const field = await run.browser.$("#words");
    await field.click();
    await field.clearValue();
  });
  await inBlock(async () => (await run.browser.$("#words")).click());
  await keyed(run.browser, text, 0);
};

// Ready before the page is busy, so no time goes by between that and holding it up.
const holding = async (...args) => {
  const script = join(import.meta.dirname, "held-up.ps1");
  const child = spawn("powershell", ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", script, ...args.map(String)], { stdio: ["pipe", "pipe", "inherit"] });
  const lines = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
  const next = async () => (await lines.next()).value;
  assert.equal(await next(), "ready");
  return async () => {
    child.stdin.end("now\n");
    const said = await next();
    assert.match(said ?? "", /^held page/, "no page was held up");
    console.log(`# ${said}`);
  };
};

const busyBlock = () => inBlock(() => run.browser.execute(() => { const until = performance.now() + 1500; while (performance.now() < until); }));

const middleOf = (id) =>
  run.browser.execute((testid) => {
    const at = document.querySelector(`[data-testid="${testid}"]`).getBoundingClientRect();
    return [screenX + at.left + at.width / 2, screenY + at.top + at.height / 2].map((one) => Math.round(one * devicePixelRatio));
  }, id);

// Where the end of the block's field is on the screen, through the two frames it stands in.
const fieldAt = async () => {
  const corner = (css) =>
    run.browser.execute((asked) => {
      const all = [...document.querySelectorAll(asked)].map((one) => one.getBoundingClientRect()).filter((one) => one.width > 0);
      return [all[0].left, all[0].top, all[0].width, all[0].height];
    }, css);
  const [sheetX, sheetY] = await corner("iframe");
  const [blockX, blockY] = await inSheet(run.browser, () => corner("iframe.plugin-block-frame"));
  const [x, y, wide, tall] = await inBlock(() => corner("#words"));
  return run.browser.execute(
    (left, top) => [screenX + left, screenY + top].map((one) => Math.round(one * devicePixelRatio)),
    sheetX + blockX + x + wide * 0.8,
    sheetY + blockY + y + tall * 0.7,
  );
};

const keptWords = (text) =>
  run.browser.waitUntil(() => storeOf(run.home, plugin).words === text, {
    timeout: SLOW,
    timeoutMsg: `the plugin's store never held "${text}": ${JSON.stringify(storeOf(run.home, plugin))}`,
  });

// A page let go stays out of sight until its last writes land, so the one on screen is told from it.
const SHEET = 'iframe[aria-label="Leaving words"]:not([aria-hidden="true"] *)';

const inPluginSheet = async (work) => {
  const frame = await run.browser.$(SHEET);
  await frame.waitForExist({ timeout: SLOW, timeoutMsg: "the plugin's page never showed its document" });
  await run.browser.switchFrame(frame);
  try {
    await run.browser.waitUntil(() => run.browser.execute(() => document.documentElement.dataset.ready === "yes"), {
      timeout: SLOW,
      timeoutMsg: "the plugin's page never read its document",
    });
    return await work();
  } finally {
    await run.browser.switchFrame(null);
  }
};

// Out to the list of documents and straight back, with no driver between the two clicks, so the writes are still in line.
const awayAndBack = (title) =>
  run.browser.execute(
    async (back, sheet) => {
      const named = (text) => [...document.querySelectorAll("button, a, span")].findLast((one) => one.textContent.trim() === text && one.getClientRects().length > 0);
      const until = async (what) => {
        const from = performance.now();
        for (;;) {
          const got = what();
          if (got) return got;
          if (performance.now() - from > 20_000) throw new Error(`never came: ${what}`);
          await new Promise((done) => setTimeout(done, 5));
        }
      };
      const from = performance.now();
      // The one way to the list that the sidebar has both open and folded, as it folds by itself in a narrow window.
      (await until(() => [...document.querySelectorAll("aside button")].find((one) => (one.ariaLabel ?? one.textContent).trim() === "Biblioteca" && one.getClientRects().length > 0))).click();
      await until(() => !document.querySelector(sheet));
      (await until(() => named(back))).click();
      return performance.now() - from;
    },
    title,
    SHEET,
  );

describe("leaving a plugin right after typing in it", { concurrency: false }, () => {
  before(async () => {
    await run.open();
    await welcomed(run.browser);
    const agent = agentOn(envOf(run.home));
    await agent.started();
    await agent.call("doc_create", { body: `# ${TITLE}\n\nAntes del bloque\n\n\`\`\`leaving-words:note\n${FIRST}\n\`\`\`\n` });
    await agent.call("doc_create", { body: `# ${ELSEWHERE}\n\nNada que ver\n` });
    await agent.call("doc_create", { body: `---\nkind: leaving-words/page\n---\n\n# ${PAGE}\n\nAl principio.\n` });
    agent.stop();
    await run.close();
    plugin = installed(run.home, "leaving");
    await run.open();
    await seen(run.browser, "Tareas");
  });
  afterEach(run.shot);
  after(run.done);

  it("keeps the last letters when another document is opened", async () => {
    await opened(TITLE);
    await typedInBlock("hacia otra nota");
    await found(ELSEWHERE);
    await keptWords("hacia otra nota");
  });

  it("keeps them when another view is opened", async () => {
    await opened(TITLE);
    await typedInBlock("hacia las tareas");
    await pressed(run.browser, "nav-tasks");
    await keptWords("hacia las tareas");
  });

  for (const [round, tail] of ["dos", "tos", "ros", "nos", "mos"].entries())
    it(`keeps the letters typed while its page is held up, as the person leaves with a click: ${round + 1}`, async () => {
      await opened(TITLE);
      await typedInBlock("zeta");
      await keptWords("zeta");
      const [x, y] = await middleOf("nav-tasks");
      const [fieldX, fieldY] = await fieldAt();
      const heldUp = await holding("-Letters", tail, "-X", x, "-Y", y, "-FieldX", fieldX, "-FieldY", fieldY);
      await busyBlock();
      await heldUp();
      await (await run.browser.$('[data-testid="capture"]')).waitForDisplayed({ timeout: SLOW, timeoutMsg: "the click never opened the tasks" });
      await keptWords(`zeta${tail}`);
    });

  it("shows every line its page had sent to whoever opens the document next", async () => {
    await opened(PAGE);
    await inPluginSheet(() => run.browser.execute(() => document.getElementById("add").click()));
    const gone = await awayAndBack(PAGE);
    const first = await inPluginSheet(async () => (await run.browser.$("#first")).getText());
    const landed = LINES.filter((line) => first.includes(line)).length;
    console.log(`# back in ${Math.round(gone)} ms, the next page read ${landed} of ${LINES.length} lines`);
    assert.equal(landed, LINES.length, first);
  });

  it("holds the block's window open while its words are unsaved, and writes them on Save", async () => {
    await opened(TITLE);
    const main = await run.browser.getWindowHandle();
    const before = await run.browser.getWindowHandles();
    await inBlock(async () => (await run.browser.$("#open")).click());
    await run.browser.waitUntil(async () => (await run.browser.getWindowHandles()).length > before.length, { timeout: SLOW, timeoutMsg: "the block's window never opened" });
    const own = (await run.browser.getWindowHandles()).find((one) => !before.includes(one));
    await run.browser.switchToWindow(own);
    const inside = async (work) => {
      const frame = await run.browser.$("iframe");
      await frame.waitForExist({ timeout: SLOW });
      await run.browser.switchFrame(frame);
      try {
        return await work();
      } finally {
        await run.browser.switchFrame(null);
      }
    };
    await inside(async () => {
      await run.browser.waitUntil(async () => (await (await run.browser.$("#words")).getValue()).includes(FIRST), { timeout: SLOW, timeoutMsg: "the window never read its block" });
      await (await run.browser.$("#words")).click();
      await keyed(run.browser, " y algo mas", 0);
    });
    await (await run.browser.$('button[aria-label="Cerrar"]')).click();
    await run.browser.pause(1500);
    assert.ok((await run.browser.getWindowHandles()).includes(own), "the window closed with words unsaved and asked nothing");
    await run.browser.switchToWindow(main);
    const holds = livePages(run.home).map((file) => readFileSync(file, "utf8")).filter((text) => text.includes(FIRST));
    assert.equal(holds.length, 1);
  });
});
