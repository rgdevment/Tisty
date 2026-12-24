import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import type { Plugin } from "vite";
import { defineConfig, mergeConfig } from "vitest/config";
import { above } from "./src/tests/above";
import app from "./vite.config";

// Stryker runs the tests from a copy of the app, where an import that climbs out of it lands nowhere.
const repository = dirname(above("features.toml", dirname(fileURLToPath(import.meta.url))));
const OUT_OF_THE_APP = "../../../";
const besideTheApp: Plugin = {
  name: "beside-the-app",
  enforce: "pre",
  async resolveId(source, importer) {
    if (
      !source.startsWith(OUT_OF_THE_APP) ||
      !importer?.replaceAll("\\", "/").includes("/src/tests/")
    )
      return;
    const found = join(repository, source.slice(OUT_OF_THE_APP.length));
    return this.resolve(found, importer, { skipSelf: true });
  },
};

// Each mutant runs every test that reaches it, and the random walks reach the whole page writer for half a minute.
export default defineConfig(async (env) =>
  mergeConfig(await app(env), {
    plugins: [besideTheApp],
    test: { exclude: ["src/tests/pageWritingFuzz.test.ts"] },
  }),
);
