import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

const HERE = dirname(fileURLToPath(import.meta.url));
// Found by walking up, so a copy in a mutation sandbox still reads the repository's languages.
const locales = (function up(from: string): string {
  const here = join(from, "locales");
  if (existsSync(join(here, "en", "meta.json"))) return here;
  const above = dirname(from);
  return above === from ? join(from, "locales") : up(above);
})(HERE);


// The studio's own run, for Stryker: its logic is tested here; the app runs the same tests with its own.
export default defineConfig({
  resolve: { alias: { "@locales": locales } },
  test: {
    environment: "jsdom",
    include: ["tests/**/*.test.ts?(x)"],
    env: { TZ: "UTC" },
    testTimeout: 30000,
  },
});
