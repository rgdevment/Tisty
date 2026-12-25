import { randomUUID } from "node:crypto";
import { once } from "node:events";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { dirname, join, relative, resolve } from "node:path";
import { added, read } from "./reading.mjs";
import { RULES } from "./rules.mjs";

// As long as Tisty waits for a page before it counts it as stopped.
export const ANSWER_MS = 10_000;
const EVENTUALLY_MS = 5_000;
const SEAL = join(import.meta.dirname, "seal.js");

const waitsFor = (method) => (method.endsWith(".changed") ? ANSWER_MS : (RULES.calls[method]?.limits.timeoutMs ?? ANSWER_MS));

// Tisty takes no larger tree of the sidebar than this, whatever its rows say.
export function treeFits(rows) {
  const { tree_rows: most, tree_levels: levels, tree_bytes: bytes } = RULES.limits;
  let left = most;
  const counted = (some, level) => {
    if (!Array.isArray(some) || some.length === 0) return true;
    left -= some.length;
    return level <= levels && left >= 0 && some.every((one) => counted(one?.rows, level + 1));
  };
  return counted(rows, 1) && Buffer.byteLength(JSON.stringify(rows ?? null)) <= bytes;
}

const TASK = { id: "01K00000000000000000000000" };
// What Tisty gives of a setting whose manifest says no default.
const UNSET = { toggle: () => false, choice: (one) => one.options[0].id, text: () => "", number: (one) => one.min, folder: () => null, list: () => null, secret: () => false };
const WRITTEN = { ...TASK, print: "0".repeat(64) };
const FETCHED = { status: 200, headers: {}, body: { text: "", cut: false } };
// Nobody has saved a secret here, and one asked for by another name, or for another host, is never sent.
const unsent = ({ url, secret }, settings) => {
  const one = settings.find(({ id, kind }) => kind === "secret" && id === secret.setting);
  const isFor = one !== undefined && URL.canParse(url) && new URL(url).hostname === one.host;
  return isFor ? refuses("unfit", { cause: "unset" })() : refuses("invalid", { field: "secret" })();
};
export const ANSWERS = {
  "tasks.list": { items: [], next: null },
  "tasks.listLists": { items: [], next: null },
  "agents.listSessions": { items: [], next: null, lead: null },
  "docs.list": { items: [], next: null },
  "docs.listFolders": { items: [], next: null },
  "tasks.search": { items: [], more: false },
  "docs.search": { items: [], more: false },
  "docs.listBlocks": { items: [], more: false },
  "links.getNetwork": { nodes: [], edges: [], near: null, leftOut: null, guessed: [], groups: [] },
  "links.getCard": null,
  "links.getPreview": null,
  "store.get": { value: null },
  "store.set": null,
  "store.delete": { deleted: false },
  "store.list": { items: [], next: null },
  "settings.get": (_, { settings = [] }) => Object.fromEntries(settings.map((one) => [one.id, one.default ?? UNSET[one.kind](one)])),
  "platform.listWsl": { items: [], next: null },
  "sync.check": { mode: "off", lastAt: null },
  "sync.run": { carried: "off" },
  "network.fetch": (asked, { settings = [] }) => (asked?.secret ? unsent(asked, settings) : FETCHED),
  "tasks.create": { ...TASK, created: true },
  "tasks.addNote": { id: "01K00000000000000000000001" },
  "tasks.listNotes": { items: [], next: null },
  "tasks.listRecords": { items: [], next: null },
  "permissions.check": { lacks: null },
  "docs.update": WRITTEN,
  "docs.append": WRITTEN,
  "docs.addEntry": WRITTEN,
  "docs.create": WRITTEN,
  "docs.unflag": WRITTEN,
  "docs.moveEntry": { id: TASK.id, removed: true, title: null },
  "permissions.ask": { lacks: null },
  "linked.list": { items: [], more: false },
  "linked.check": { items: [], next: null },
  "linked.ask": { answer: "done", approved: [] },
  "linked.propose": { answer: "done", items: [] },
  "linked.resolve": { answer: "done", items: [] },
  "processes.run": { answer: "declined", code: null, error: null, timedOut: false, tookMs: null },
  "agents.check": { doorOpen: true, folder: null, held: 0, consented: false, allOn: false, agents: [], home: null },
  "agents.list": { items: [], next: null },
  "agents.getWaiting": { files: null, memories: [] },
  "agents.getReaders": { readers: [], short: [] },
  "agents.planSkill": { items: [], next: null },
  "agents.get": null,
  "agents.getDiff": { items: [], more: false },
  "agents.keep": { answer: "done" },
  "agents.setHere": { answer: "done" },
  "agents.addLead": { answer: "done" },
  "agents.createRule": { answer: "done", id: "simulated" },
  "agents.copyRule": { answer: "done", id: "simulated" },
  "agents.createSkill": { answer: "done", id: "simulated" },
  "agents.moveSkill": { answer: "done" },
  "agents.listHooks": { items: [], next: null },
  "agents.createHook": { answer: "done", id: "simulated" },
  "agents.setHook": { answer: "done" },
  "agents.runHook": {
    answer: "done",
    code: 0,
    error: { text: "", cut: false },
    timedOut: false,
    tookMs: 1,
    needs: null,
  },
  "agents.setHookEntry": { answer: "done" },
  "agents.openImport": { answer: "declined", brought: 0 },
  "agents.getMeters": { hooks: [], skills: [], countsSkills: false },
  "notices.show": { shown: true },
  "ui.open": null,
  "ui.copy": null,
  "ui.save": { answer: "done" },
  "ui.leave": null,
  "ui.setItems": null,
  "tree.show": (asked) => (treeFits(asked?.rows) ? null : refuses("too-big")()),
  "block.get": (_, { language }) => ({ language, source: "" }),
  "block.resize": null,
  "block.open": null,
  "block.setDrawing": null,
  "block.propose": null,
  "block.hold": null,
  "block.update": null,
  "sheet.hold": null,
  "sheet.resize": null,
  "card.resize": null,
  "card.openMenu": null,
  "card.copyPath": null,
};

/// What a plugin keeps under store.own, for as long as the test lasts.
export function kept() {
  const store = new Map();
  return {
    "store.get": ({ key }) => ({ value: store.get(key) ?? null }),
    "store.set": ({ key, value }) => void store.set(key, structuredClone(value)),
    "store.delete": ({ key }) => ({ deleted: store.delete(key) }),
    "store.list": () => ({ items: [...store.keys()].sort(), next: null }),
  };
}
export const BY_NAME = ["tasks.get", "docs.get", "links.getFile", "linked.get", "agents.getCopy", "agents.getHook"];

const TOKENS = ["bg", "panel", "rail", "desk", "sheet", "ink", "soft", "faint", "accent", "line", "hair", "hover", "active", "accent-soft"];
const HUES = ["red", "orange", "amber", "green", "teal", "blue", "indigo", "purple", "pink", "brown", "gray", "coral"];
// The pages that have each call. One that is not here is in all of them, and from any other page Tisty has no such call.
const ASKING = ["main", "view", "card"];
const BEHIND = ["main", "view"];
export const PAGES = {
  "ui.open": ["main", "view", "block", "sheet", "card"],
  "ui.copy": ["view", "block", "block-window", "sheet", "card"],
  "ui.save": ["view", "block", "block-window"],
  "ui.leave": ["view"],
  "linked.ask": BEHIND,
  "linked.check": ["main", "view", "block", "block-window", "block-picture"],
  "linked.propose": ASKING,
  "linked.resolve": ASKING,
  "agents.keep": ASKING,
  "agents.setHere": ASKING,
  "agents.addLead": ASKING,
  "agents.createRule": ASKING,
  "agents.copyRule": ASKING,
  "agents.createSkill": ASKING,
  "agents.moveSkill": ASKING,
  "agents.createHook": ASKING,
  "agents.setHook": ASKING,
  "agents.setHookEntry": ASKING,
  "agents.runHook": ASKING,
  "agents.openImport": BEHIND,
  "processes.run": BEHIND,
  "sync.run": BEHIND,
  "notices.show": BEHIND,
  "block.get": ["block", "block-window"],
  "block.resize": ["block"],
  "block.open": ["block"],
  "block.setDrawing": ["block"],
  "block.propose": ["block-window"],
  "block.update": ["block-window"],
  "block.hold": ["block-window"],
  "sheet.hold": ["sheet"],
  "sheet.resize": ["sheet"],
  "card.resize": ["card"],
  "card.openMenu": ["card"],
  "card.copyPath": ["card"],
};
const LAYOUTS = { "sheet.hold": "own", "sheet.resize": "days" };
const hasCall = (method, page, entry, contributes) =>
  (!Object.hasOwn(PAGES, method) || PAGES[method].includes(page)) &&
  (!Object.hasOwn(LAYOUTS, method) || added(contributes, "sheets").some((one) => one.entry === entry && one.layout === LAYOUTS[method]));

const SIZED = {
  documentBytes: ["text"],
  scriptBytes: ["script"],
  sentBytes: ["body"],
  sourceCharacters: ["source"],
  svgCharacters: ["svg"],
  textCharacters: ["text", "png"],
  valueBytes: ["value"],
};
// What the store keeps is counted as the JSON it is written in, quotes and all.
const longIn = (limit, value) => {
  const text = limit === "valueBytes" ? JSON.stringify(value) : String(value);
  return limit.endsWith("Bytes") ? Buffer.byteLength(text) : text.length;
};
const allAt = (value, path) =>
  path.split(/(?=\[\])|\./).reduce((some, step) => some.flatMap((one) => (step === "[]" ? (Array.isArray(one) ? one : []) : [one?.[step]])), [value]);

const breaks = (value, { maxLength, minLength, maxItems, minItems, maximum, minimum }) => {
  if (typeof value === "number") return value > maximum || value < minimum;
  if (Array.isArray(value)) return value.length > maxItems || value.length < minItems;
  return typeof value === "string" && ([...value].length > maxLength || [...value].length < minLength);
};

/// What Tisty refuses a call for by how much it says, or nothing.
export function tooMuch(method, args) {
  const { limits, arguments: bounds = {}, refusals } = RULES.calls[method] ?? { limits: {}, refusals: [] };
  for (const [limit, names] of Object.entries(SIZED)) {
    const field = names.find((one) => args[one] !== undefined && args[one] !== null && longIn(limit, args[one]) > limits[limit]);
    if (field) return refusals.includes("too-big") ? { error: "too-big" } : { error: "invalid", data: { field } };
  }
  for (const [path, bound] of Object.entries(bounds)) {
    if (allAt(args, path).some((one) => breaks(one, bound))) return { error: "invalid", data: { field: path.split(/[.[]/)[0] } };
  }
  return null;
}

const SHEET = { doc: "2026-01-01-sheet.md", title: "Sheet", pageOfTitle: null, today: "2026-01-01", writable: true };
const CARD = { doc: "2026-01-01-card.md", locked: false, editing: false, rowsAbove: false };
// Told of what the person had open only where the plugin may read it: a document by its file, and a task by its id.
const mayRead = (id, permissions) => permissions.includes(id.endsWith(".md") ? "docs.read" : "tasks.read");
export const helloIn = (language, page = "view", permissions = [], near = null) => ({
  kind: "hello",
  api: RULES.api.split(".", 2).join("."),
  page,
  permissions,
  look: lookIn(language),
  ...(page === "view" && near !== null && mayRead(near, permissions) && { near }),
  ...(page === "sheet" && { sheet: { ...SHEET } }),
  ...(page === "card" && { card: CARD }),
});
const pagesOf = (entry, contributes) => {
  const is = (kind, field = "entry") => added(contributes, kind).some((one) => one[field] === entry);
  const them = [
    is("cards") && "card",
    is("sheets") && "sheet",
    is("blocks") && "block",
    is("blocks", "window") && "block-window",
    is("blocks", "picture") && "block-picture",
    is("views") && "view",
    entry === "index.html" && "main",
  ].filter(Boolean);
  return them.length > 0 ? them : ["view"];
};
const pageOf = (entry, contributes) => pagesOf(entry, contributes)[0];
export const lookIn = (language) => ({
  theme: Object.fromEntries(TOKENS.map((one) => [one, "#808080"])),
  hues: Object.fromEntries(HUES.map((one) => [one, "#808080"])),
  urgent: "#808080",
  lift: "none",
  shade: "none",
  block: "#808080",
  onAccent: "#ffffff",
  dark: false,
  language,
  size: 16,
});

const COMES_WITH = {
  denied: { lacks: { by: "person", permission: "gesture", ask: "now" } },
  unfit: { cause: "change" },
};
class Refused extends Error {
  constructor(why, data) {
    super(why);
    this.data = data;
  }
}
export const refuses = (why, data = COMES_WITH[why]) => () => {
  throw new Refused(why, data);
};

export function held({ address, hello, inDocument, isWhole }) {
  let into = document.body;
  if (inDocument) {
    const sheet = document.createElement("iframe");
    into.append(sheet);
    into = sheet.contentDocument.body;
  }
  const frame = into.ownerDocument.createElement("iframe");
  frame.setAttribute("sandbox", "allow-scripts");
  frame.setAttribute("allow", "");
  frame.style.colorScheme = hello.look.dark ? "dark" : "light";
  frame.referrerPolicy = "no-referrer";
  // As the window shows it: beside the sidebar and under the header, which leaves somewhere to press outside of it.
  if (isWhole) Object.assign(frame.style, { position: "fixed", left: "240px", top: "44px", width: "calc(100% - 240px)", height: "calc(100% - 44px)", border: "0" });
  into.append(frame);
  // Laid out before it loads: a page in a process of its own is otherwise 0 by 0 when it starts.
  frame.getBoundingClientRect();
  const { port1, port2 } = new MessageChannel();
  const [answers, asked] = [new Map(), []];
  let [hungry, loads] = [null, 0];
  const send = (message) => port1.postMessage(JSON.stringify({ jsonrpc: "2.0", ...message }));
  const heard = (data) => {
    try {
      return typeof data === "string" ? JSON.parse(data) : null;
    } catch {
      return null;
    }
  };
  port1.onmessage = ({ data }) => {
    const said = heard(data);
    if (said?.jsonrpc !== "2.0") return console.error("sent a message that is not JSON-RPC 2.0, which Tisty refuses");
    if (said.method === undefined) return answers.get(said.id)?.({ ok: "result" in said, value: said.result ?? null, error: said.error ?? null });
    const call = { id: said.id, method: String(said.method), args: said.params };
    if (!hungry) return asked.push(call);
    hungry(call);
    hungry = null;
  };
  window.tisty = {
    loads: () => loads,
    next: () => asked.shift() ?? new Promise((done) => (hungry = done)),
    reply: (id, said) => send({ id, ...said }),
    ask: (method, args) =>
      new Promise((done) => {
        const id = answers.size + 1;
        answers.set(id, done);
        send({ id, method, params: args ?? {} });
      }),
    loaded: new Promise((done) => {
      frame.addEventListener("load", () => {
        loads += 1;
        if (loads > 1) return;
        frame.contentWindow.postMessage(hello, "*", [port2]);
        done(true);
      });
    }),
  };
  frame.src = address;
}

const MEASURED = ["--disable-features=IsolateSandboxedIframes", "--disable-site-isolation-trials"];

async function launched(args) {
  const { chromium } = await import("playwright-core");
  const missing = [];
  for (const channel of [undefined, "msedge", "chrome"]) {
    try {
      return await chromium.launch({ channel, args });
    } catch (error) {
      missing.push(error.message.split("\n")[0]);
    }
  }
  throw new Error(`no Chromium, Edge or Chrome opens here: run npx playwright-core install chromium\n${missing.join("\n")}`);
}

// Enough of a library Tisty lends for a page to open and draw something.
const LENT = {
  "mermaid@12": `export default { initialize() {}, render: async () => ({ svg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><path d="M0 0h10v10z"/></svg>' }) };`,
};

function lending(built, uses) {
  const declared = JSON.parse(readFileSync(join(built, "manifest.json"), "utf8")).uses ?? [];
  for (const name of Object.keys(uses)) if (!declared.includes(name)) throw new Error(`manifest.json does not declare ${name} in its uses`);
  return (path) => {
    const [, name, file] = /^@uses\/([^/]+)\/(.+)$/.exec(path) ?? [];
    if (!declared.includes(name)) return null;
    if (!Object.hasOwn(uses, name)) return file === "library.js" ? (LENT[name] ?? null) : null;
    const at = file === "library.js" ? resolve(uses[name]) : join(dirname(resolve(uses[name])), file);
    return existsSync(at) ? readFileSync(at) : null;
  };
}

async function served(built, told, uses) {
  const lent = lending(built, uses);
  let own = "";
  const server = createServer((request, response) => {
    const { pathname } = new URL(request.url, "http://127.0.0.1");
    const path = pathname.startsWith(`/${told.id}/`) ? pathname.slice(told.id.length + 2) : null;
    if (pathname === "/") return response.writeHead(200, { "content-type": "text/html" }).end("<!doctype html><title>Tisty</title>");
    const library = path === null ? null : lent(path);
    if (library !== null) return response.writeHead(200, { ...RULES.headers, "Content-Type": RULES.kinds.js }).end(library);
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
  const close = () => {
    server.closeAllConnections();
    server.close();
  };
  return { origin, own, close };
}

export const answering = ({ told, granted, answers = {}, broken = [] }) => async (entry, method, args = {}, heard = () => {}, page = pageOf(entry, told.contributes)) => {
  const no = (error) => ({ ok: false, error });
  if (!Object.hasOwn(told.methods, method) || !hasCall(method, page, entry, told.contributes)) return no("unknown");
  if (typeof args !== "object" || args === null || Array.isArray(args)) return no("invalid");
  heard(args);
  const opens = told.methods[method];
  const shut = opens.length > 0 && !opens.some((one) => granted.has(one));
  const asks = (id) => told.permissions.some((one) => one.id === id);
  const lacked = shut ? (opens.find(asks) ?? opens[0]) : told.also?.[method]?.find((one) => !granted.has(one));
  if (lacked !== undefined) {
    const ask = asks(lacked) ? "settings" : "never";
    return { ...no("denied"), data: { lacks: { by: "person", permission: lacked, ask } } };
  }
  const over = tooMuch(method, args);
  if (over) return { ok: false, ...over };
  if (method === "block.update" && answers["block.get"]?.asks) return { ...no("unfit"), data: COMES_WITH.unfit };
  const block = told.contributes.blocks.find((one) => [one.entry, one.window, one.picture].includes(entry));
  const answer = Object.hasOwn(answers, method) ? answers[method] : BY_NAME.includes(method) ? refuses("missing") : ANSWERS[method];
  if (answer === undefined) return no("failed");
  try {
    const value = typeof answer === "function" ? await answer(args, { language: block?.language ?? "", settings: added(told.contributes, "settings") }) : answer;
    return { ok: true, value: value ?? null };
  } catch (error) {
    if (!(error instanceof Refused)) broken.push(error);
    return error instanceof Refused ? { ...no(error.message), data: error.data } : no("failed");
  }
};

const saidOf = (error) => `What Tisty says of ${error}, in the language of the person.`;

export const wired = ({ ok, value, error, data }) =>
  ok
    ? { result: value }
    : { error: { code: RULES.refusals[error], message: error, data: { ...data, said: saidOf(error) } } };

const within = (ms, doing) => {
  let late;
  const over = new Promise((done) => (late = setTimeout(done, ms, undefined)));
  return Promise.race([doing, over]).finally(() => clearTimeout(late));
};

export async function simulated({ built, told, without = [], answers = {}, language = "en", uses = {}, measured = false }) {
  const granted = new Set(told.permissions.map((one) => one.id).filter((id) => !without.includes(id)));
  const [calls, scripts, broken, pages] = [[], [], [], []];
  const server = await served(built, told, uses);
  let browser;
  try {
    browser = await launched(measured ? MEASURED : []);
  } catch (error) {
    server.close();
    throw error;
  }

  const answered = answering({ told, granted, answers, broken });

  const taken = async (page, entry, kind, { id, method, args }) => {
    const call = { method, args: null, refused: null };
    calls.push(call);
    const said = await answered(entry, method, args, (read) => (call.args = read), kind);
    if (!said.ok) call.refused = said.error;
    await page.evaluate(([to, what]) => window.tisty.reply(to, what), [id, wired(said)]);
  };

  const hearing = async (page, entry, kind) => {
    for (;;) taken(page, entry, kind, await page.evaluate(() => window.tisty.next())).catch(() => {});
  };

  const open = async (entry, { page: kind = pageOf(entry, told.contributes), sheet, near = null } = {}) => {
    if (!pagesOf(entry, told.contributes).includes(kind)) throw new Error(`manifest.json does not open ${entry} as a page of kind ${kind}`);
    if (near !== null && kind !== "view") throw new Error(`${entry} is not the page of a view, and only a view is told what the person had open`);
    const page = await browser.newPage();
    pages.push(page);
    await page.addInitScript({ path: SEAL });
    if (measured) await page.coverage.startJSCoverage({ resetOnNavigation: false });
    const said = new Set();
    page.on("console", (one) => one.type() === "error" && said.add(one.text()));
    page.on("pageerror", (one) => said.add(String(one)));
    await page.goto(`${server.origin}/`);
    const inDocument = kind === "block";
    const hello = helloIn(language, kind, [...granted], near);
    if (sheet && !hello.sheet) throw new Error(`${entry} is not the page of a sheet`);
    if (sheet) Object.assign(hello.sheet, sheet.doc === null && { title: null }, sheet);
    const isWhole = ["view", "block-window"].includes(kind) || (kind === "sheet" && told.contributes.sheets?.some((one) => one.entry === entry && one.layout === "own"));
    await page.evaluate(held, { address: server.own + entry, hello, inDocument, isWhole });
    hearing(page, entry, kind).catch(() => {});
    const loaded = (await within(ANSWER_MS, page.evaluate(() => window.tisty.loaded))) === true;
    return {
      page,
      said,
      loaded,
      frame: page.frames().find((one) => one.url().startsWith(server.own)),
      ask: (method, args) => within(waitsFor(method), page.evaluate(([what, by]) => window.tisty.ask(what, by), [method, args])),
      wentAway: async () => (await page.evaluate(() => window.tisty.loads())) > 1,
    };
  };

  const measure = async (page) => {
    if (!measured || page.isClosed()) return;
    for (const { url, functions } of await page.coverage.stopJSCoverage()) {
      if (url.startsWith(server.own)) scripts.push({ path: decodeURI(url.slice(server.own.length)), functions });
    }
  };

  const close = async () => {
    try {
      for (const page of pages) await measure(page);
    } finally {
      await browser.close();
      server.close();
    }
    if (broken.length > 0) throw broken[0];
  };
  return { open, close, calls, scripts };
}

/// Looks again until it is so: what a page asks of Tisty, or draws, comes a moment after what set it off.
export async function eventually(isSo, what) {
  let isOver = false;
  const looking = async () => {
    while (!isOver && !(await isSo())) await new Promise((done) => setTimeout(done, 20));
    return true;
  };
  const came = await within(EVENTUALLY_MS, looking()).finally(() => (isOver = true));
  if (!came) throw new Error(`it never came to be that ${what}`);
}

export async function tisty(t, { without = [], answers = {}, language = "en", uses = {} } = {}) {
  const built = join(process.cwd(), "package");
  const reading = read(built);
  if (reading.refused) throw new Error(`Tisty would refuse the package: ${reading.refused.join("; ")}`);
  const asks = reading.told.permissions.map((one) => one.id);
  for (const id of without) if (!asks.includes(id)) throw new Error(`manifest.json does not ask for ${id}, so nobody can take it away`);
  for (const name of Object.keys(answers)) if (!Object.hasOwn(reading.told.methods, name)) throw new Error(`Tisty has no call named ${name}`);
  const seen = process.env.TISTY_SEEN;
  const mine = await simulated({ built, told: reading.told, without, answers: { ...kept(), ...answers }, language, uses, measured: Boolean(seen) });
  const opened = [];
  t.after(async () => {
    try {
      await mine.close();
    } finally {
      if (seen) {
        mkdirSync(seen, { recursive: true });
        const test = relative(process.cwd(), process.argv[1]).replaceAll("\\", "/");
        const calls = mine.calls.map(({ method, refused }) => ({ method, refused }));
        // Windows gives the number of a process that ended to another, whose tests would write over these.
        writeFileSync(join(seen, `${randomUUID()}.json`), JSON.stringify({ test, opened, calls, scripts: mine.scripts }));
      }
    }
  });
  const open = async (entry, how) => {
    if (!Object.hasOwn(reading.told.headers, entry)) throw new Error(`the package has no ${entry}`);
    const one = await mine.open(entry, how);
    if (!one.loaded || !(await one.ask("ping", null))) throw new Error(`${entry} did not answer Tisty: ${[...one.said].join("; ") || "it said nothing"}`);
    opened.push(entry);
    return one;
  };
  const views = new Map();
  let behind;
  const main = async () => {
    if (!behind || (await behind).page.isClosed()) behind = open("index.html", { page: "main" });
    return behind;
  };
  const reply = async (one, method, args) => {
    const said = await one.ask(method, args);
    if (!said) throw new Error(`the plugin did not answer ${method} in ${waitsFor(method) / 1000} s`);
    return { ok: said.ok, value: said.ok ? said.value : null, refused: said.ok ? null : { message: said.error?.message ?? "failed", data: said.error?.data ?? null } };
  };
  return {
    calls: mine.calls,
    asked: (method) => mine.calls.filter((one) => one.method === method),
    open: async (entry, how) => {
      const page = how?.page ?? pageOf(entry, reading.told.contributes);
      const one = await (page === "main" ? main() : open(entry, how));
      views.set(one.frame, one);
      return one.frame;
    },
    ask: (view, method, args = null) => reply(views.get(view), method, args),
    command: async (command, on = {}) => {
      return (await reply(await main(), "command.run", { ...on, command })).ok;
    },
  };
}
