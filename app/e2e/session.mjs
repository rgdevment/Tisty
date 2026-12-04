// Opens the real desktop app through tauri-driver and msedgedriver, on a data profile that is thrown away.
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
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

const listening = async (url) => {
  for (let tries = 0; tries < 100; tries += 1) {
    if (await fetch(url).then((r) => r.ok, () => false)) return;
    await new Promise((wait) => setTimeout(wait, 100));
  }
  throw new Error(`nothing answered at ${url}`);
};

export const profile = () => {
  const home = mkdtempSync(join(tmpdir(), "tisty-e2e-"));
  const env = {
    // The store lives in sandboxes/e2e under these, and a profile keeps the single-instance lock out of the way of a Tisty that is open.
    TISTY_PROFILE: "e2e",
    TISTY_DATA: join(home, "data"),
    TISTY_CONFIG: join(home, "config"),
    TISTY_CACHE: join(home, "cache"),
    WEBVIEW2_USER_DATA_FOLDER: join(home, "webview"),
  };
  return { home, env, drop: () => process.env.TISTY_E2E_KEEP || rmSync(home, { recursive: true, force: true }) };
};

// The app also keeps a small window for quick capture (620 wide, hidden until the shortcut), and WebDriver may hand over either one first.
const inTheMainWindow = async (browser) => {
  for (let tries = 0; tries < 50; tries += 1) {
    for (const handle of await browser.getWindowHandles()) {
      await browser.switchToWindow(handle);
      if (await browser.execute(() => document.visibilityState === "visible" && innerWidth > 700)) return;
    }
    await new Promise((wait) => setTimeout(wait, 200));
  }
  throw new Error("the main window never showed");
};

export const starting = async (env) => {
  if (!existsSync(APP)) throw new Error(`there is no debug build at ${APP}: run npx tauri build --debug --no-bundle`);
  const edge = await driverFor(await webview2Version());
  const driver = spawn(process.env.TISTY_E2E_TAURI_DRIVER ?? "tauri-driver", ["--port", String(PORT), "--native-port", String(NATIVE_PORT), "--native-driver", edge], {
    env: { ...process.env, ...env },
    stdio: "ignore",
  });
  await listening(`http://127.0.0.1:${PORT}/status`);
  const browser = await remote({
    hostname: "127.0.0.1",
    port: PORT,
    logLevel: "error",
    capabilities: { "tauri:options": { application: APP } },
  });
  await inTheMainWindow(browser);
  return {
    browser,
    stop: async () => {
      await browser.deleteSession().catch(() => {});
      await run("taskkill", ["/pid", String(driver.pid), "/T", "/F"]);
      await new Promise((wait) => setTimeout(wait, 3000));
    },
  };
};
