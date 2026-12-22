import { copyFileSync, mkdirSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "vite";

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, "package");

const CARRIED = [
  "manifest.json",
  "LICENSE",
  "README.md",
  "locales/es.json",
  "locales/en.json",
  "locales/fr.json",
];

rmSync(out, { recursive: true, force: true });
await build({
  root: join(here, "src"),
  base: "./",
  logLevel: "warn",
  configFile: false,
  build: {
    outDir: out,
    emptyOutDir: true,
    target: "es2022",
    modulePreload: false,
    assetsInlineLimit: 0,
    sourcemap: false,
    rolldownOptions: {
      input: { index: join(here, "src/index.html"), sheet: join(here, "src/sheet.html") },
      output: {
        entryFileNames: "[name].js",
        chunkFileNames: "[name].js",
        assetFileNames: "[name][extname]",
      },
    },
  },
});
for (const name of CARRIED) {
  mkdirSync(dirname(join(out, name)), { recursive: true });
  copyFileSync(join(here, name), join(out, name));
}
copyFileSync(join(here, "icons-notice.txt"), join(out, "NOTICES.txt"));
