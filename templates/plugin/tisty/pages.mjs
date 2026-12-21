import { once } from "node:events";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

// How long a page has to answer Tisty once it said hello, and how long it is then watched for errors.
const ANSWER_MS = 5_000;
const WATCHED_MS = 1_000;
const SEAL = fileURLToPath(new URL("./seal.js", import.meta.url));

const TASK = { id: "01K00000000000000000000000" };
// What Tisty would answer someone with nothing written yet. A read by an id or a path is refused: there is none to name.
export const ANSWERS = {
  "tasks.list": { items: [], next: null },
  "docs.list": { items: [], next: null },
  "tasks.search": { found: [], more: false },
  "docs.search": { found: [], more: false },
  "links.network": { nodes: [], edges: [] },
  "links.card": null,
  "files.thumb": null,
  "store.get": null,
  "store.set": null,
  "store.delete": false,
  "store.keys": [],
  "settings.get": {},
  "platform.wsl.list": [],
  "sync.status": { mode: "off", last: null },
  "sync.round": { carried: "off" },
  "network.fetch": { status: 200, headers: {}, body: { text: "", cut: false } },
  "tasks.create": TASK,
  "tasks.update": TASK,
  "tasks.steps": TASK,
  "tasks.note": TASK,
  "linked.list": { items: [], more: false },
  "linked.get": { path: "", body: { text: "", cut: false } },
  "linked.check": { items: [], next: null },
  "linked.ask": { answer: "done", approved: [] },
  "linked.propose": { answer: "done", items: [] },
  "linked.resolve": { answer: "done", items: [] },
  "processes.run": { answer: "declined" },
  "ui.open": null,
  "ui.copy": null,
  "ui.leave": null,
  "block.size": null,
  "block.open": null,
  "block.propose": null,
  "block.write": null,
};
// Chromium says this of Tisty's own policy, which names a directive it does not know yet: nothing the plugin did.
const OURS = "Unrecognized Content-Security-Policy directive 'webrtc'.";
const TOKENS = ["bg", "panel", "rail", "desk", "sheet", "ink", "soft", "faint", "accent", "line", "hair", "hover", "active", "accent-soft"];
const HUES = ["red", "orange", "amber", "green", "teal", "blue", "indigo", "purple", "pink", "brown", "gray", "coral"];
const LOOK = {
  theme: Object.fromEntries(TOKENS.map((one) => [one, "#808080"])),
  hues: Object.fromEntries(HUES.map((one) => [one, "#808080"])),
  urgent: "#808080",
  lift: "none",
  dark: false,
  language: "en",
};

// Runs in the page that stands for Tisty's window: one frame, held as Tisty holds it, and the calls it must answer.
function hosted({ address, look, answers, opens, language, commands, answerMs, watchedMs }) {
  return new Promise((done) => {
    const frame = document.createElement("iframe");
    frame.setAttribute("sandbox", "allow-scripts");
    frame.setAttribute("allow", "");
    frame.referrerPolicy = "no-referrer";
    const { port1, port2 } = new MessageChannel();
    const asked = new Map();
    const wrong = [];
    let loads = 0;
    const answered = (method, args) =>
      new Promise((settled) => {
        const id = asked.size + 1;
        const late = setTimeout(() => {
          wrong.push(`did not answer ${method === "ping" ? "Tisty" : `the command ${args.command}`} in ${answerMs / 1000} s`);
          settled();
        }, answerMs);
        asked.set(id, () => {
          clearTimeout(late);
          settled();
        });
        port1.postMessage({ kind: "call", id, method, args: JSON.stringify(args) });
      });
    port1.onmessage = ({ data }) => {
      if (data?.kind === "reply") return asked.get(data.id)?.();
      if (data?.kind !== "call") return;
      const reply = (said) => port1.postMessage({ kind: "reply", id: data.id, ...said });
      if (data.method === "block.read") return reply({ ok: true, value: JSON.stringify({ language, source: "" }) });
      if (!Object.hasOwn(opens, data.method)) return reply({ ok: false, error: "unknown" });
      if (!opens[data.method]) return reply({ ok: false, error: "denied" });
      if (!Object.hasOwn(answers, data.method)) return reply({ ok: false, error: "denied" });
      reply({ ok: true, value: JSON.stringify(answers[data.method]) });
    };
    const loaded = new Promise((settled) => {
      const late = setTimeout(() => {
        wrong.push(`did not load in ${answerMs / 1000} s`);
        settled(false);
      }, answerMs);
      frame.addEventListener("load", () => {
        loads += 1;
        if (loads > 1) return wrong.push("went to another page, which Tisty stops it for");
        clearTimeout(late);
        frame.contentWindow.postMessage({ tisty: 1, kind: "hello", look }, "*", [port2]);
        settled(true);
      });
    });
    frame.src = address;
    document.body.append(frame);
    void loaded.then(async (there) => {
      if (there) {
        await answered("ping", null);
        for (const command of commands) await answered("command", { command });
      }
      setTimeout(() => done(wrong), watchedMs);
    });
  });
}

// Playwright's own Chromium when it is there; if not, the Edge or Chrome of the computer, which open a page the same.
async function launched() {
  const { chromium } = await import("playwright-core");
  const missing = [];
  for (const channel of [undefined, "msedge", "chrome"]) {
    try {
      return await chromium.launch({ channel });
    } catch (error) {
      missing.push(error.message.split("\n")[0]);
    }
  }
  throw new Error(`no Chromium, Edge or Chrome opens here: run npx playwright-core install chromium\n${missing.join("\n")}`);
}

/** Opens each page the manifest names as Tisty would, and tells what went wrong in any of them. */
export async function opened(built, told) {
  if (told.entries.length === 0) return [];
  let own = "";
  const server = createServer((request, response) => {
    const { pathname } = new URL(request.url, "http://127.0.0.1");
    const path = pathname.startsWith(`/${told.id}/`) ? pathname.slice(told.id.length + 2) : null;
    if (pathname === "/") return response.writeHead(200, { "content-type": "text/html" }).end("<!doctype html><title>Tisty</title>");
    if (path === null || !Object.hasOwn(told.headers, path)) {
      return response.writeHead(pathname === "/favicon.ico" ? 204 : 404).end();
    }
    const headers = Object.entries(told.headers[path]).map(([name, value]) => [name, value.replaceAll("{own}", own)]);
    response.writeHead(200, Object.fromEntries(headers)).end(readFileSync(join(built, path)));
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  const origin = `http://127.0.0.1:${server.address().port}`;
  own = `${origin}/${told.id}/`;
  const granted = new Set(told.permissions.map((one) => one.id));
  const opens = Object.fromEntries(Object.entries(told.methods).map(([name, by]) => [name, by.some((one) => granted.has(one))]));
  let browser;
  try {
    browser = await launched();
    const wrong = [];
    for (const entry of told.entries) {
      const page = await browser.newPage();
      await page.addInitScript({ path: SEAL });
      const said = new Set();
      page.on("console", (one) => {
        if (one.type() === "error" && one.text() !== OURS) said.add(one.text());
      });
      page.on("pageerror", (one) => said.add(String(one)));
      await page.goto(`${origin}/`);
      const block = told.contributes.blocks.find((one) => [one.entry, one.window, one.picture].includes(entry));
      const amiss = await page.evaluate(hosted, {
        address: own + entry,
        look: LOOK,
        answers: ANSWERS,
        opens,
        language: block?.language ?? "",
        commands: entry === "index.html" ? told.contributes.commands.map((one) => one.id) : [],
        answerMs: ANSWER_MS,
        watchedMs: WATCHED_MS,
      });
      wrong.push(...[...amiss, ...said].map((one) => `${entry}: ${one}`));
      await page.close();
    }
    return wrong;
  } finally {
    await browser?.close();
    server.closeAllConnections();
    server.close();
  }
}
