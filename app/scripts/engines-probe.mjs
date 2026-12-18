// Temporary probe, never committed: each Enter on the short page, with what moved last.
import { chromium, webkit } from "playwright";
import { PIECES } from "./engines/cases.mjs";
import { handsOn, launched, opened } from "./engines/hands.mjs";
import { pageOf, SPOTS } from "./engines/lengthy.mjs";
import { calmed, keyed, watched } from "./engines/paced.mjs";
import { served } from "./engines/served.mjs";

const ROUNDS = Number(process.env.ROUNDS ?? 3);
const ENGINE = process.env.ENGINE === "webkit" ? webkit : chromium;
const DOC = pageOf(Number(process.env.CHAPTERS ?? 1));
const WORD = "Control+Backspace";
const many = (times, kind, key) => Array.from({ length: times }, () => [kind, key]);
const letters = (said) => [...said].map((one) => ["letter", one]);
const STEPS = [
  ...letters(" uno dos tres cuatro"),
  ...many(4, "word", WORD),
  ...letters(" cinco seis"),
  ...many(10, "backspace", "Backspace"),
  ...[1, 2, 3, 4].flatMap(() => [["enter", "Enter"], ...letters("nuevo")]),
  ...many(12, "backspace", "Backspace"),
];

const spy = () => {
  const frame = document.querySelector("#root iframe");
  const doc = frame.contentDocument;
  const view = frame.contentWindow;
  window.probe = { at: 0, log: [] };
  view.addEventListener("keydown", () => {
    window.probe.at = performance.now();
    window.probe.log = [];
  }, true);
  for (const kind of ["mousemove", "scroll", "resize"])
    (kind === "resize" ? view : doc).addEventListener(kind, (event) => {
      window.probe.log.push(`${(performance.now() - window.probe.at).toFixed(1)} event ${kind} ${event.clientX ?? ""},${event.clientY ?? ""} on=${event.target?.nodeName ?? event.target} y=${view.scrollY} se=${doc.scrollingElement?.scrollTop} h=${doc.scrollingElement?.scrollHeight}/${view.innerHeight}`);
    }, true);
  const name = (node) => {
    if (!node) return "?";
    if (node.nodeType === 3) return `#text<${name(node.parentElement)}`;
    const cls = typeof node.className === "string" && node.className ? `.${node.className.split(/\s+/).slice(0, 2).join(".")}` : "";
    return `${node.nodeName.toLowerCase()}${cls}`;
  };
  new MutationObserver((records) => {
    const t = performance.now() - window.probe.at;
    for (const one of records) {
      const what = one.type === "attributes" ? `attr ${one.attributeName}` : one.type === "childList" ? `child +${one.addedNodes.length}-${one.removedNodes.length} ${[...one.addedNodes, ...one.removedNodes].map(name).slice(0, 2).join(",")}` : "text";
      window.probe.log.push(`${t.toFixed(1)} ${what} @${name(one.target)}`);
    }
  }).observe(doc.documentElement, { childList: true, subtree: true, attributes: true, characterData: true });
  const rendered = window.paced.rendered;
  window.paced.rendered = (ms) => {
    window.probe.log.push(`${(performance.now() - window.probe.at).toFixed(1)} rendered ${ms.toFixed(1)}`);
    rendered(ms);
  };
};

const frameOf = (page) => page.frames().find((other) => other !== page.mainFrame() && !other.isDetached());

const server = await served("docsPaced.tsx");
const rows = [];
try {
  const { browser, page } = await launched(ENGINE, server.url);
  await page.evaluate((doc) => window.engines.open(doc), PIECES);
  await page.waitForTimeout(3000);
  await opened(page, server.url);
  for (let round = 0; round < ROUNDS; round++) {
    for (const [spotName, spot] of Object.entries(SPOTS)) {
      await page.evaluate((one) => window.engines.open(one), DOC);
      const frame = frameOf(page);
      await watched(page);
      await page.evaluate(spy);
      await calmed(page, 500);
      const hands = handsOn(page, frame);
      await hands.clickAt(spot.words);
      await calmed(page, 400);
      let enter = 0;
      for (const [kind, step] of STEPS) {
        const one = await keyed(page, step);
        if (kind !== "enter") continue;
        const log = await page.evaluate(() => window.probe.log);
        rows.push({ round, spot: spotName, enter: enter++, work: one.work, ms: one.ms, core: one.core, log });
      }
    }
  }
  await browser.close();
} finally {
  await server.close();
}
for (const one of rows) {
  console.log(`r${one.round} ${one.spot.padEnd(6)} #${one.enter} work ${one.work.toFixed(1).padStart(5)} frame ${one.ms.toFixed(1).padStart(5)} core ${one.core.toFixed(1).padStart(5)} ${one.log.filter((l) => l.includes('event scroll')).map((l) => `scroll@${l.split(' ')[0]}`).join(' ')}`);
  if (process.env.LOG) for (const line of one.log) console.log(`      ${line}`);
}
const sorted = rows.map((one) => one.work).sort((a, b) => a - b);
console.log(`median ${sorted[Math.floor(sorted.length / 2)].toFixed(1)} of ${sorted.length}; scrolled ${rows.filter((one) => one.log.some((l) => l.includes('event scroll'))).length}; over 12 ms ${rows.filter((one) => one.work > 12).length}`);
