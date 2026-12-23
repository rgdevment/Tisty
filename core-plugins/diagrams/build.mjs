import { copyFileSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { build } from "vite";

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, "package");

// What travels beside the built view: the package Tisty reads, checks and serves, byte for byte.
export const CARRIED = [
  "manifest.json",
  "LICENSE",
  "README.md",
  "locales/es.json",
  "locales/en.json",
  "locales/fr.json",
  ...readdirSync(join(here, "starts")).map((name) => `starts/${name}`),
];

rmSync(out, { recursive: true, force: true });
await build({
  root: join(here, "src"),
  base: "./",
  logLevel: "warn",
  configFile: false,
  plugins: [react(), tailwindcss()],
  build: {
    outDir: out,
    emptyOutDir: true,
    target: "es2022",
    modulePreload: false,
    assetsInlineLimit: 0,
    sourcemap: false,
    rolldownOptions: {
      input: ["block.html", "window.html", "picture.html"].map((page) => join(here, "src", page)),
      output: {
        entryFileNames: "[name].js",
        chunkFileNames: "[name].js",
        assetFileNames: "[name][extname]",
      },
    },
  },
});
mkdirSync(out, { recursive: true });
for (const name of CARRIED) {
  mkdirSync(dirname(join(out, name)), { recursive: true });
  copyFileSync(join(here, name), join(out, name));
}

// The minified view drops its packages' licence headers, so their notices travel beside it.
const lock = JSON.parse(readFileSync(join(here, "package-lock.json"), "utf8"));
const bundled = Object.entries(lock.packages)
  .filter(([path, one]) => path && !one.dev && !one.link)
  .map(([path, one]) => ({ path, name: path.replace(/^.*node_modules\//, ""), version: one.version }))
  .sort((one, other) => (one.name < other.name ? -1 : 1));
// Out of React's own repository, under React's licence, which its package leaves out.
const UNDER = { "react-compiler-runtime": "react" };
const notices = bundled.map(({ path, name, version }) => {
  const from = join(here, UNDER[name] ? `node_modules/${UNDER[name]}` : path);
  const licence = readdirSync(from).find((file) => /^(licen[cs]e|copying)/i.test(file));
  if (!licence) throw new Error(`${name} ships no licence file to carry`);
  const text = readFileSync(join(from, licence), "utf8").replace(/\r\n/g, "\n").trim();
  return `${name} ${version}\n\n${text}\n`;
});
writeFileSync(join(out, "NOTICES.txt"), notices.join("\n---\n\n"));
