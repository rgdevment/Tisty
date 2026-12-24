import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { build } from "vite";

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
  plugins: [react(), tailwindcss()],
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
  "ART.md",
  "README.md",
  ...["locales", "starts"].flatMap((folder) => readdirSync(join(here, folder)).map((name) => `${folder}/${name}`)),
];
for (const name of carried) {
  mkdirSync(dirname(join(out, name)), { recursive: true });
  copyFileSync(join(here, name), join(out, name));
}

// Out of React's own repository, under React's licence, which its package leaves out.
const UNDER = { "react-compiler-runtime": "react" };
const lock = JSON.parse(readFileSync(join(here, "package-lock.json"), "utf8"));
const notices = Object.entries(lock.packages)
  .filter(([path, one]) => path && !one.dev && !one.link)
  .map(([path, { version }]) => ({ path, name: path.replace(/^.*node_modules\//, ""), version }))
  .sort((one, other) => (one.name < other.name ? -1 : 1))
  .map(({ path, name, version }) => {
    const from = join(here, UNDER[name] ? `node_modules/${UNDER[name]}` : path);
    const licence = readdirSync(from).find((file) => /^(licen[cs]e|copying)/i.test(file));
    if (!licence) throw new Error(`${name} ships no licence file to carry`);
    return `${name} ${version}\n\n${readFileSync(join(from, licence), "utf8").replaceAll("\r\n", "\n").trim()}\n`;
  });
if (notices.length > 0) writeFileSync(join(out, "NOTICES.txt"), notices.join("\n---\n\n"));

for (const page of pages) if (!existsSync(join(out, page))) throw new Error(`the build left no ${page}`);
