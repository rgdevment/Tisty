// Opens the real desktop app through tauri-driver and msedgedriver, on a data profile that is thrown away.
import { spawn } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, openSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { remote } from "webdriverio";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const PORT = 4444;
const NATIVE_PORT = 4445;
const WEBVIEW2 = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";

export const APP = process.env.TISTY_E2E_APP ?? join(root, "target", "debug", "tisty-gui.exe");

const run = (command, args) =>
  new Promise((done) => {
    const child = spawn(command, args, { stdio: ["ignore", "pipe", "ignore"] });
    let out = "";
    child.stdout.on("data", (chunk) => {
      out += chunk;
    });
    child.on("error", () => done(""));
    child.on("close", () => done(out));
  });

// msedgedriver has to match the WebView2 runtime the app draws in, which is not always the Edge that is installed.
export const webview2Version = async () => {
  const key = (...parts) => [...parts, "Microsoft", "EdgeUpdate", "Clients", WEBVIEW2].join(String.fromCharCode(92));
  for (const hive of [key("HKLM", "SOFTWARE", "WOW6432Node"), key("HKLM", "SOFTWARE"), key("HKCU", "SOFTWARE")]) {
    const out = await run("reg", ["query", hive, "/v", "pv"]);
    const found = /pv\s+REG_SZ\s+(\S+)/.exec(out);
    if (found) return found[1];
  }
  throw new Error("the WebView2 runtime is not installed");
};

const driverFor = async (version) => {
  if (process.env.TISTY_E2E_DRIVER) return process.env.TISTY_E2E_DRIVER;
  const { download } = await import("edgedriver");
  const cache = join(process.env.LOCALAPPDATA ?? tmpdir(), "tisty-e2e", `msedgedriver-${version}`);
  mkdirSync(cache, { recursive: true });
  const binary = join(cache, "msedgedriver.exe");
  if (!existsSync(binary)) await download(version, cache);
  return binary;
};

// Every command sent to the window and its answer, with the time, so a case that stops says which one was never answered.
// One for the whole process, as its client keeps the first file it was given open.
const ASKED = join(tmpdir(), `tisty-e2e-asked-${process.pid}.log`);
process.env.WDIO_LOG_PATH = ASKED;
process.on("exit", () => rmSync(ASKED, { force: true }));

const ANSWERS_WITHIN = 30_000;

// A driver that takes the question and never answers it held this for good, with the app not even opened: it fails here, and says so.
const listening = async (url) => {
  for (let tries = 0; tries < 100; tries += 1) {
    const said = await fetch(url, { signal: AbortSignal.timeout(ANSWERS_WITHIN) }).then((r) => r.ok, (why) => why);
    if (said === true) return;
    if (said.name === "TimeoutError") throw new Error(`the driver at ${url} took the question and did not answer in ${ANSWERS_WITHIN} ms`);
    await new Promise((wait) => setTimeout(wait, 100));
  }
  throw new Error(`nothing answered at ${url}`);
};

// For what is only asked while leaving: a window that no longer answers would hold each for 90 s, past the end of the case file.
const briefly = (work) => Promise.race([work.catch(() => {}), new Promise((wait) => setTimeout(wait, 15_000))]);

// Where a failed run leaves what it saw, for CI to upload.
const evidence = (home, name) => {
  const out = process.env.E2E_OUT;
  if (!out) return;
  const into = name ? join(out, name) : out;
  mkdirSync(into, { recursive: true });
  for (const [from, file] of [
    [join(home, "driver.log"), "tauri-driver.log"],
    [ASKED, "asked.log"],
    [appLog(home), "tisty.log"],
  ]) {
    if (existsSync(from)) copyFileSync(from, join(into, file));
  }
  // The .md the app saved, so a case that compares words leaves both sides behind.
  const store = kept(home);
  for (const file of markdownIn(store)) {
    copyFileSync(file, join(into, `store-${relative(store, file).replaceAll(/[\\/]+/g, "_")}`));
  }
  for (const file of draftFiles(home)) copyFileSync(file, join(into, `draft-${basename(file)}`));
};

const tail = (file, only = /./) =>
  existsSync(file)
    ? readFileSync(file, "utf8")
        .split(/\r?\n/)
        .filter((line) => only.test(line))
        .slice(-40)
        .map((line) => line.slice(0, 300))
        .join("\n")
    : "(none)";

// Where it stopped: the last commands and answers, what the driver and the app wrote, and each process with its state and the CPU it spent,
// which tells a window that waits from one that spins.
const whereItStopped = async (home) => {
  console.log(`# asked of the window, the newest last:
${tail(ASKED, /^\d{4}-\S+ \w+ \S+ (COMMAND|RESULT|WebDriverError)/)}
# tauri-driver said:
${tail(join(home, "driver.log"))}
# tisty.log:
${tail(appLog(home))}`);
  for (const image of ["tisty-gui.exe", "msedgewebview2.exe", "msedgedriver.exe"])
    console.log(`# processes:
${await run("tasklist", ["/v", "/fi", `imagename eq ${image}`])}`);
};

export const profile = (name) => {
  const home = mkdtempSync(join(tmpdir(), "tisty-e2e-"));
  const env = {
    // The store lives in sandboxes/e2e under these, and a profile keeps the single-instance lock out of the way of a Tisty that is open.
    TISTY_PROFILE: "e2e",
    TISTY_DATA: join(home, "data"),
    TISTY_CONFIG: join(home, "config"),
    TISTY_CACHE: join(home, "cache"),
    WEBVIEW2_USER_DATA_FOLDER: join(home, "webview"),
  };
  return { home, env, keep: () => evidence(home, name), drop: () => process.env.TISTY_E2E_KEEP || rmSync(home, { recursive: true, force: true }) };
};

// The app also keeps a small window for quick capture (620 wide, hidden until the shortcut), and WebDriver may hand over either one first.
const inTheMainWindow = async (browser) => {
  for (let tries = 0; tries < 50; tries += 1) {
    for (const handle of await browser.getWindowHandles()) {
      await browser.switchToWindow(handle);
      // Right after a launch the window can still show a blank document, which refuses the storage a case reads next.
      const ready = () => {
        try {
          localStorage.length;
          return document.visibilityState === "visible" && innerWidth > 700 && document.readyState === "complete";
        } catch {
          return false;
        }
      };
      if (await browser.execute(ready)) return;
    }
    await new Promise((wait) => setTimeout(wait, 200));
  }
  throw new Error("the main window never showed");
};

// A case file that outlives its 180 s is killed as it stands, with no error of its own, so what it was doing is told just before.
const TOLD_AT = 165_000;

export const starting = async (env, home) => {
  if (!existsSync(APP)) throw new Error(`there is no debug build at ${APP}: run pnpm exec tauri build --debug --no-bundle`);
  const version = await webview2Version();
  const edge = await driverFor(version);
  console.log(`# WebView2 runtime ${version}, driver ${edge}`);
  const logFile = join(home, "driver.log");
  const driver = spawn(process.env.TISTY_E2E_TAURI_DRIVER ?? "tauri-driver", ["--port", String(PORT), "--native-port", String(NATIVE_PORT), "--native-driver", edge], {
    env: { ...process.env, ...env },
    stdio: ["ignore", openSync(logFile, "a"), openSync(logFile, "a")],
  });
  // Only told: a case that is slow and well goes on as if nothing had been said.
  const late = setTimeout(() => {
    console.log("# this case file is about to run out of time");
    whereItStopped(home).catch((why) => console.log(`# and where it stopped could not be told: ${why}`));
  }, TOLD_AT - process.uptime() * 1000);
  late.unref();
  const stop = async (browser) => {
    if (browser) await briefly(browser.deleteSession());
    clearTimeout(late);
    await run("taskkill", ["/pid", String(driver.pid), "/T", "/F"]);
    await run("taskkill", ["/im", "tisty-gui.exe", "/T", "/F"]);
    await run("taskkill", ["/im", "msedgedriver.exe", "/T", "/F"]);
    await new Promise((wait) => setTimeout(wait, 3000));
  };
  try {
    await listening(`http://127.0.0.1:${PORT}/status`);
    const browser = await remote({
      hostname: "127.0.0.1",
      port: PORT,
      logLevel: "info",
      connectionRetryCount: 0,
      connectionRetryTimeout: 90_000,
      capabilities: { "tauri:options": { application: APP } },
    });
    await inTheMainWindow(browser);
    return { browser, stop: () => stop(browser) };
  } catch (error) {
    await whereItStopped(home);
    await stop();
    throw error;
  }
};

// What a case does in the window, the way a person does it.
export const SLOW = 20_000;

export const byId = (browser, id) => browser.$(`[data-testid="${id}"]`);

export const pressed = async (browser, id) => {
  const one = await byId(browser, id);
  await one.waitForClickable({ timeout: SLOW });
  await one.click();
};

export const typed = async (browser, id, text) => {
  const one = await byId(browser, id);
  await one.waitForClickable({ timeout: SLOW });
  await one.click();
  await browser.keys([...text, "Enter"]);
};

// One key at a time, where the focus already is, with no click first: the page draws between keys, as it does for a person.
export const keyed = async (browser, keys, pace = 80) => {
  for (const key of typeof keys === "string" ? [...keys] : keys) {
    await browser.keys(key);
    if (pace) await browser.pause(pace);
  }
};

export const shown = (browser) => browser.execute(() => document.body.innerText);

export const seen = (browser, text) =>
  browser.waitUntil(async () => (await shown(browser)).includes(text), {
    timeout: SLOW,
    timeoutMsg: `the window never showed "${text}"`,
  });

export const gone = (browser, text) =>
  browser.waitUntil(async () => !(await shown(browser)).includes(text), {
    timeout: SLOW,
    timeoutMsg: `the window still shows "${text}"`,
  });

// The page a document or a task is written on lives in a frame of its own, named by its title; a plugin's frame is labelled with its id.
const SHEET = "iframe[title]:not([aria-label]):not([aria-hidden])";

const shownSheet = async (browser) => {
  for (const one of await browser.$$(SHEET)) if (await one.isDisplayed()) return one;
  return null;
};

export const inSheet = async (browser, work) => {
  let frame = null;
  await browser.waitUntil(async () => Boolean((frame = await shownSheet(browser).catch(() => null))), {
    timeout: SLOW,
    timeoutMsg: "the window shows no page",
  });
  await browser.switchFrame(frame);
  try {
    return await work();
  } finally {
    await browser.switchFrame(null);
  }
};

export const sheet = (browser) => inSheet(browser, () => browser.execute(() => document.body.innerText));

export const written = (browser, text) =>
  browser.waitUntil(async () => (await sheet(browser).catch(() => "")).includes(text), {
    timeout: SLOW,
    timeoutMsg: `the page never held "${text}"`,
  });

// The last step of the welcome: gone, closed to any other answer while it writes, or open as if none had been given.
const lastStep = () => {
  const no = document.querySelector('[data-testid="welcome-agents-no"]');
  return no === null ? "gone" : no.disabled ? "writing" : "open";
};

const PLUGINS_STEP = '[data-testid="welcome-plugins-next"]';

// A first run asks for a language, a mode and agents: answered in Spanish, alone, with no agents. A window built with the
// plugins on presents them before the agents.
export const welcomed = async (browser) => {
  for (const id of ["welcome-tongue-es", "welcome-alone", "welcome-not-now"]) await pressed(browser, id);
  const next = await browser.$(`${PLUGINS_STEP}, [data-testid="welcome-agents-no"]`);
  await next.waitForClickable({ timeout: SLOW });
  if (await browser.$(PLUGINS_STEP).isExisting()) await pressed(browser, "welcome-plugins-next");
  await pressed(browser, "welcome-agents-no");
  // The last answer sows the lists before the window is free, and the guide is written after: how long each took is told.
  const asked = Date.now();
  await browser.waitUntil(async () => (await browser.execute(lastStep)) !== "open", {
    timeout: SLOW,
    timeoutMsg: "the window never took the last answer of the welcome",
  });
  await browser.waitUntil(async () => (await browser.execute(lastStep)) === "gone", {
    timeout: SLOW,
    timeoutMsg: "the welcome took its last answer and is still sowing the lists",
  });
  console.log(`# the welcome let the window go ${Date.now() - asked} ms after its last answer`);
  // A case goes on once the guide is in, so none of its pages lands while the case is typing; the notice is put off.
  const ready = await byId(browser, "guide-ready-later");
  await ready.waitForClickable({ timeout: 90_000, timeoutMsg: "the guide was never told ready after the welcome" });
  console.log(`# the guide was in ${Date.now() - asked} ms after the last answer`);
  await ready.click();
  await pressed(browser, "nav-tasks");
  await (await byId(browser, "capture")).waitForDisplayed({ timeout: SLOW });
};

// The store of the e2e profile: documents and task pages are plain .md files under it.
export const kept = (home) => join(home, "data", "sandboxes", "e2e");

// The app writes its log under the profile's own config, as it does the store under the profile's data.
const ownFiles = (home) => join(home, "config", "sandboxes", "e2e", "private");
const appLog = (home) => join(ownFiles(home), "tisty.log");

const draftFiles = (home) => {
  const dir = join(ownFiles(home), "drafts");
  return existsSync(dir) ? readdirSync(dir).map((one) => join(dir, one)) : [];
};

// The words a draft holds: written whole in its first line, then one change a line, as the app reads it back.
const draftWords = (text) => {
  const [whole, ...changes] = text.split("\n").filter(Boolean).map((line) => JSON.parse(line));
  return changes.reduce((words, one) => words.slice(0, one.from) + one.insert + words.slice(one.to), whole.words);
};

const heldDraft = (home, text) =>
  draftFiles(home).some((file) => {
    try {
      return draftWords(readFileSync(file, "utf8")).includes(text);
    } catch {
      return false;
    }
  });

/** Every draft on the disk as it stands, for a case that fails to tell. */
export const draftsSaid = (home) =>
  draftFiles(home)
    .map((file) => `${basename(file)}:\n${readable(file) ?? "(unreadable)"}`)
    .join("\n") || "no draft";

// What the app promises: a key is on the disk as soon as the write before it ends, never at the save.
const DRAFTED_WITHIN = 1000;

export const drafted = async (home, text) => {
  const until = Date.now() + DRAFTED_WITHIN;
  while (Date.now() < until) {
    if (heldDraft(home, text)) return;
    await new Promise((wait) => setTimeout(wait, 10));
  }
  throw new Error(`no draft on the disk held "${text}" within ${DRAFTED_WITHIN} ms; the disk had ${draftsSaid(home)}`);
};

const markdownIn = (dir) =>
  existsSync(dir)
    ? readdirSync(dir, { recursive: true })
        .map(String)
        .filter((one) => one.endsWith(".md"))
        .map((one) => join(dir, one))
    : [];

// The pages as they stand: the versions each one had before are kept beside them, in `history/`, with the same words.
export const livePages = (home) => markdownIn(join(kept(home), "docs"));

// A page with no title and no words yet, as Ctrl+N opens it: what it says while empty is drawn, never written.
const blank = () => document.querySelector(".page")?.innerText.trim() === "";

// Ctrl+N writes the document to the disk before the window turns to it, and until then the page on screen still takes the
// keys: a case goes on once the disk holds one more page and the window shows it, blank.
export const newPage = async (browser, home) => {
  const before = livePages(home).length;
  await browser.keys(["Control", "n"]);
  await browser.waitUntil(
    async () => livePages(home).length > before && (await inSheet(browser, () => browser.execute(blank)).catch(() => false)),
    { timeout: SLOW, timeoutMsg: "Ctrl+N never showed a new blank page" },
  );
  await browser.pause(2000);
};

const readable = (file) => {
  try {
    return readFileSync(file, "utf8");
  } catch {
    return null;
  }
};

/**
 * The .md the app saved that holds `marker`, read once it stopped changing for `still` ms.
 * Words typed after the marker may still be on their way, so a single read is never enough.
 * A key typed into a file already saved is waited for with `held`: the file counts once its text passes it,
 * as a save that lands later than `still` would otherwise leave the file as it was before the key.
 */
export const savedMarkdown = async (home, marker, { still = 2500, timeout = SLOW, held = () => true } = {}) => {
  const root = kept(home);
  const until = Date.now() + timeout;
  let last = null;
  let since = 0;
  let seenLast = null;
  while (Date.now() < until) {
    const found = livePages(home)
      .map((file) => ({ file, text: readable(file) }))
      .filter((one) => one.text?.includes(marker));
    if (found.length > 1) throw new Error(`more than one saved file holds "${marker}": ${found.map((one) => relative(root, one.file)).join(", ")}`);
    seenLast = found[0]?.text ?? seenLast;
    const now = found[0] && held(found[0].text) ? found[0] : null;
    if (now && last && now.file === last.file && now.text === last.text) {
      if (Date.now() - since >= still) return now;
    } else {
      last = now;
      since = Date.now();
    }
    await new Promise((wait) => setTimeout(wait, 250));
  }
  const files = markdownIn(root).map((file) => relative(root, file));
  const lastly = seenLast === null ? "" : `; the file with it last read:\n${seenLast}`;
  throw new Error(`no saved file held "${marker}" as asked and stayed still for ${still} ms; the store has ${files.length ? files.join(", ") : "no .md"}${lastly}`);
};

// One app on a profile of its own for a whole file: opened before its cases, shot when one fails, thrown away after.
export const driving = (name) => {
  const home = profile(name);
  const run = {
    home: home.home,
    app: undefined,
    get browser() {
      return run.app.browser;
    },
    open: async () => {
      run.app = await starting(home.env, home.home);
    },
    close: async () => {
      await run.app?.stop();
      run.app = undefined;
      home.keep();
    },
    shot: async (test) => {
      const into = process.env.TVM_OUT ?? process.env.E2E_SHOTS ?? process.env.E2E_OUT;
      if (test.passed || !into || !run.app) return;
      mkdirSync(into, { recursive: true });
      await briefly(run.app.browser.saveScreenshot(join(into, `${test.name.replaceAll(/[^\w-]+/g, "-")}.png`)));
    },
    done: async () => {
      await run.close();
      home.drop();
    },
  };
  return run;
};
