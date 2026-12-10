// Draws the README cover from hero.html with Chrome and ffmpeg.
// Usage: node assets/hero/hero.mjs [--still=ms] [--out=dir]
import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const PAGE = join(HERE, "hero.html");
const WIDTH = 960;
const HEIGHT = 640;
const SCALE = 1.5;
const FPS = 15;
const NAME = "en-hero";

const CHROMES = [
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "C:/Program Files (x86)/Google/Chrome/Application/chrome.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome",
  "/usr/bin/chromium",
  "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
];

const args = process.argv.slice(2);
const option = (name) => args.find((a) => a.startsWith(`--${name}=`))?.slice(name.length + 3);
const still = option("still");
if (still !== undefined && !Number.isFinite(Number(still))) throw new Error(`--still takes milliseconds, not ${still}`);
const outDir = resolve(option("out") ?? (still ? tmpdir() : join(HERE, "..", "screens", "hero")));

const chrome = CHROMES.find((path) => existsSync(path));
if (!chrome) throw new Error("no Chrome to draw with");

async function browser() {
  const profile = mkdtempSync(join(tmpdir(), "hero-chrome-"));
  const child = spawn(chrome, [
    "--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`,
    "--hide-scrollbars", "--force-color-profile=srgb", "about:blank",
  ], { stdio: ["ignore", "ignore", "pipe"] });
  const url = await new Promise((done, fail) => {
    let said = "";
    child.stderr.on("data", (chunk) => {
      said += chunk;
      const found = said.match(/ws:\/\/\S+/);
      if (found) done(found[0]);
    });
    child.on("exit", () => fail(new Error(`Chrome left: ${said}`)));
  });
  const port = new URL(url).port;
  const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
  const page = targets.find((t) => t.type === "page");
  const socket = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((done) => socket.addEventListener("open", done, { once: true }));
  let next = 0;
  const waiting = new Map();
  socket.addEventListener("message", (event) => {
    const reply = JSON.parse(event.data);
    if (!reply.id || !waiting.has(reply.id)) return;
    const { done, fail } = waiting.get(reply.id);
    waiting.delete(reply.id);
    if (reply.error) fail(new Error(reply.error.message));
    else done(reply.result);
  });
  const send = (method, params = {}) => new Promise((done, fail) => {
    const id = ++next;
    waiting.set(id, { done, fail });
    socket.send(JSON.stringify({ id, method, params }));
  });
  const close = async () => {
    socket.close();
    const gone = new Promise((done) => child.once("exit", done));
    child.kill();
    await gone;
    try {
      rmSync(profile, { recursive: true, force: true, maxRetries: 5 });
    } catch {
      console.warn(`left the Chrome profile behind: ${profile}`);
    }
  };
  const evaluate = async (expression) => {
    const { result, exceptionDetails } = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (exceptionDetails) throw new Error(`${expression}: ${exceptionDetails.exception?.description ?? exceptionDetails.text}`);
    return result.value;
  };
  return { send, evaluate, close };
}

async function ready(evaluate) {
  for (let tries = 0; tries < 100; tries++) {
    if (await evaluate(`document.readyState === "complete" && typeof render === "function"`)) return;
    await new Promise((done) => setTimeout(done, 100));
  }
  throw new Error("the scene never loaded");
}

async function frames({ send, evaluate }, pick, dir) {
  await send("Emulation.setDeviceMetricsOverride", { width: WIDTH, height: HEIGHT, deviceScaleFactor: SCALE, mobile: false });
  await send("Page.enable");
  await send("Page.navigate", { url: pathToFileURL(PAGE).href });
  await ready(evaluate);
  await evaluate("document.fonts.ready.then(() => measure())");
  const moments = pick(await evaluate("LOOP"));
  for (const [index, ms] of moments.entries()) {
    await evaluate(`render(${ms})`);
    const { data } = await send("Page.captureScreenshot", { format: "png" });
    writeFileSync(join(dir, `${String(index).padStart(4, "0")}.png`), Buffer.from(data, "base64"));
  }
}

function ffmpeg(list) {
  const run = spawnSync("ffmpeg", ["-hide_banner", "-loglevel", "error", "-y", ...list], { stdio: "inherit" });
  if (run.status !== 0) throw new Error("ffmpeg failed");
}

mkdirSync(outDir, { recursive: true });
const session = await browser();
const work = mkdtempSync(join(tmpdir(), "hero-"));
try {
  if (still) {
    await frames(session, () => [Number(still)], work);
    const shot = join(outDir, `${NAME}-${still}.png`);
    ffmpeg(["-i", join(work, "0000.png"), shot]);
    console.log(shot);
  } else {
    const everyFrame = (loop) => Array.from({ length: Math.round((loop / 1000) * FPS) }, (_, i) => (i * 1000) / FPS);
    await frames(session, everyFrame, work);
    const webp = join(outDir, `${NAME}.webp`);
    ffmpeg([
      "-framerate", String(FPS), "-i", join(work, "%04d.png"),
      "-c:v", "libwebp_anim", "-lossless", "1", "-quality", "100", "-compression_level", "6",
      "-preset", "drawing", "-loop", "0", webp,
    ]);
    console.log(webp);
  }
} finally {
  rmSync(work, { recursive: true, force: true });
  await session.close();
}
