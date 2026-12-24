import { copyFileSync, mkdirSync, readdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "vite";
import { globeShaders } from "./src/ui/graph/globe-shader.ts";

const here = longNamed(dirname(fileURLToPath(import.meta.url)));
const out = join(here, "package");

function longNamed(path) {
  try {
    const real = realpathSync.native(path);
    return real.startsWith("\\\\") ? path : real;
  } catch {
    return path;
  }
}

const pages = readdirSync(join(here, "src")).filter((name) => name.endsWith(".html"));

await build({
  root: join(here, "src"),
  base: "./",
  configFile: false,
  logLevel: "warn",
  // The globe turns inside the shaders of sigma, which are changed as they are bundled.
  plugins: [globeShaders({ mustSew: true })],
  // The page starts only a classic worker from a blob.
  worker: { format: "iife" },
  build: {
    outDir: out,
    emptyOutDir: true,
    target: "es2022",
    modulePreload: false,
    assetsInlineLimit: 0,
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

const carried = [
  "manifest.json",
  "LICENSE",
  "README.md",
  ...readdirSync(here).filter((name) => /^(?:ART|guide(?:\.[a-z]+)?)\.md$/.test(name)),
  ...readdirSync(join(here, "locales")).map((name) => `locales/${name}`),
];
for (const name of carried) {
  mkdirSync(dirname(join(out, name)), { recursive: true });
  copyFileSync(join(here, name), join(out, name));
}

const lock = JSON.parse(readFileSync(join(here, "package-lock.json"), "utf8"));
const notices = Object.entries(lock.packages)
  .filter(([path, one]) => path && !one.dev && !one.link)
  .map(([path, { version }]) => {
    const licence = readdirSync(join(here, path)).find((name) => /^(licen[cs]e|copying)/i.test(name));
    if (!licence) throw new Error(`${path} ships no licence file to carry`);
    return `${path.replace(/^.*node_modules\//, "")} ${version}\n\n${readFileSync(join(here, path, licence), "utf8").trim()}\n`;
  });
// The icons are drawn in the code, so their notice is carried by hand.
notices.push(readFileSync(join(here, "icons-notice.txt"), "utf8").replace(/\r\n/g, "\n"));
writeFileSync(join(out, "NOTICES.txt"), notices.join("\n---\n\n"));
