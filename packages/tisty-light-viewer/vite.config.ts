import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import solid from "@solidjs/vite-plugin";
import { defineConfig } from "vitest/config";
import { fromShared } from "../../app/scripts/sharedLibraries";

const here = dirname(fileURLToPath(import.meta.url));
// Found by walking up, so a copy in a mutation sandbox still reads the repository's languages.
const locales = (function up(from: string): string {
  const here = join(from, "locales");
  if (existsSync(join(here, "en", "meta.json"))) return here;
  const above = dirname(from);
  return above === from ? join(from, "locales") : up(above);
})(here);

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
    css: { include: [/tisty-sheet[\\/]src[\\/]page\.css/] },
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
