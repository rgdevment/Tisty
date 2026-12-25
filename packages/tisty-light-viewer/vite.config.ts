import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import solid from "@solidjs/vite-plugin";
import { defineConfig } from "vitest/config";

const here = dirname(fileURLToPath(import.meta.url));
// Found by walking up, so a copy in a mutation sandbox still reads the repository's own files.
const inRepository = (path: string, from = here): string => {
  const found = join(from, path);
  if (existsSync(found)) return found;
  const above = dirname(from);
  return above === from ? join(here, "../..", path) : inRepository(path, above);
};
const locales = dirname(dirname(inRepository("locales/en/meta.json")));
const { fromShared }: typeof import("../../app/scripts/sharedLibraries") = await import(
  pathToFileURL(inRepository("app/scripts/sharedLibraries.ts")).href
);

export default defineConfig(({ command }) => ({
  root: here,
  base: command === "serve" ? "/viewer/" : "./",
  plugins: [solid(), fromShared()],
  resolve: { alias: { "@locales": locales } },
  build: {
    outDir: join(here, "../../app/dist/viewer"),
    emptyOutDir: true,
    manifest: true,
    target: "es2022",
  },
  test: {
    environment: "jsdom",
    css: { include: [/tisty-sheet[\\/]src[\\/]page\.css/, /src[\\/]frame\.css/] },
    include: ["tests/**/*.test.ts?(x)"],
    env: { TZ: "UTC" },
    server: { deps: { inline: [/solid-js/, /@solidjs/] } },
    coverage: {
      provider: "v8" as const,
      reporter: ["text-summary", "lcov"],
      reportsDirectory: "coverage",
      include: ["src/**/*.{ts,tsx}"],
      exclude: ["src/main.tsx", "src/host.ts"],
    },
  },
}));
