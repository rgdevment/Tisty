import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "vite";

const here = longNamed(dirname(fileURLToPath(import.meta.url)));
const out = join(here, "package");

// Vite knows each file by its long name, and Windows may hand this folder over by a short one, like RUNNER~1. On a
// drive of the network or of memory it keeps the drive's letter, as Vite does.
function longNamed(path) {
  try {
    const real = realpathSync.native(path);
    return real.startsWith("\\\\") ? path : real;
  } catch {
    return path;
  }
}

// Each page Tisty opens: index.html hears the commands and is never shown, view.html is the view.
const pages = readdirSync(join(here, "src")).filter((name) => name.endsWith(".html"));

await build({
  root: join(here, "src"),
  base: "./",
  configFile: false,
  logLevel: "warn",
  build: {
    outDir: out,
    emptyOutDir: true,
    target: "es2022",
    modulePreload: false,
    // Tisty serves a plugin its own files and nothing inline, so everything stays a file.
    assetsInlineLimit: 0,
    // The check measures the tests with them and takes them out: the code is the same with and without.
    sourcemap: process.env.TISTY_MAPS ? "hidden" : false,
    rolldownOptions: {
      input: pages.map((name) => join(here, "src", name)),
      output: {
        entryFileNames: "[name].js",
        chunkFileNames: "[name].js",
        assetFileNames: "[name][extname]",
      },
    },
  },
});

// What travels beside the code, as it is written here.
const carried = [
  "manifest.json",
  "LICENSE",
  "README.md",
  ...readdirSync(here).filter((name) => /^guide(\.[a-z]+)?\.md$/.test(name)),
  ...readdirSync(join(here, "locales")).map((name) => `locales/${name}`),
];
for (const name of carried) {
  mkdirSync(dirname(join(out, name)), { recursive: true });
  copyFileSync(join(here, name), join(out, name));
}

// Building drops the licence of each library the code brings, and most of them ask for it to travel along.
const lock = JSON.parse(readFileSync(join(here, "package-lock.json"), "utf8"));
const notices = Object.entries(lock.packages)
  .filter(([path, one]) => path && !one.dev && !one.link)
  .map(([path, { version }]) => {
    const licence = readdirSync(join(here, path)).find((name) => /^(licen[cs]e|copying)/i.test(name));
    if (!licence) throw new Error(`${path} ships no licence file to carry`);
    return `${path.replace(/^.*node_modules\//, "")} ${version}\n\n${readFileSync(join(here, path, licence), "utf8").trim()}\n`;
  });
if (notices.length > 0) writeFileSync(join(out, "NOTICES.txt"), notices.join("\n---\n\n"));

if (!existsSync(join(out, "index.html"))) throw new Error("src/index.html is the page that hears the commands");
