import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { build, type Plugin } from "vite";

const here = dirname(fileURLToPath(import.meta.url));
export const TABLES = join(here, "../../crates/tisty-plugin/src/libraries");
const ENTRY = "library.js";

// Each library the installer carries once: the window, the light viewer and the plugins that declare it load the same files.
const SHARED = ["mermaid"];

const installed = (name: string): string => {
  const at = createRequire(import.meta.url).resolve(`${name}/package.json`);
  return JSON.parse(readFileSync(at, "utf8")).version;
};

/** What a plugin's manifest declares: the package and its major version. */
export const namedAs = (name: string, version: string) => `${name}@${version.split(".")[0]}`;

const filesIn = (folder: string): string[] =>
  readdirSync(folder, { recursive: true, withFileTypes: true })
    .filter((one) => one.isFile())
    .map((one) =>
      join(one.parentPath, one.name)
        .slice(folder.length + 1)
        .replace(/\\/g, "/"),
    )
    .sort();

/** As `sha256sum` writes it, under the exact version it was made from. */
export const tableOf = (name: string, version: string, folder: string): string => {
  const lines = filesIn(folder).map(
    (file) =>
      `${createHash("sha256")
        .update(readFileSync(join(folder, file)))
        .digest("hex")}  ${file}`,
  );
  return `# ${name} ${version}\n${lines.join("\n")}\n`;
};

const laid = async (name: string, into: string) => {
  const virtual = `\0shared:${name}`;
  rmSync(into, { recursive: true, force: true });
  await build({
    configFile: false,
    root: here,
    publicDir: false,
    logLevel: "warn",
    base: "./",
    plugins: [
      {
        name: "tisty-shared-entry",
        resolveId: (id) => (id === virtual ? id : undefined),
        load: (id) =>
          id === virtual ? `export { default } from ${JSON.stringify(name)};` : undefined,
      },
    ],
    build: {
      outDir: into,
      emptyOutDir: true,
      target: "es2022",
      modulePreload: false,
      chunkSizeWarningLimit: 4096,
      rolldownOptions: {
        input: virtual,
        preserveEntrySignatures: "strict",
        output: {
          entryFileNames: ENTRY,
          chunkFileNames: "[name]-[hash].js",
        },
      },
    },
  });
};

/** Leaves the shared libraries out of a bundle, to be loaded from the one copy the app is served with. */
export const fromShared = (): Plugin => ({
  name: "tisty-from-shared",
  apply: "build",
  enforce: "pre",
  resolveId(id) {
    if (!SHARED.includes(id)) return undefined;
    return { id: `/libraries/${namedAs(id, installed(id))}/${ENTRY}`, external: "absolute" };
  },
});

/** Builds each of them under `into` and holds it to its table, or writes the table anew. */
export const builtInto = async (into: string, writing = false) => {
  for (const name of SHARED) {
    const version = installed(name);
    const named = namedAs(name, version);
    await laid(name, join(into, named));
    const now = tableOf(name, version, join(into, named));
    const table = join(TABLES, `${named}.sha256`);
    if (writing) {
      writeFileSync(table, now);
      continue;
    }
    if (!existsSync(table) || readFileSync(table, "utf8").replace(/\r\n/g, "\n") !== now)
      throw new Error(
        `${named} is not what its table in crates/tisty-plugin says: run pnpm run libraries in app and commit it. If two builds of the same version differ, no plugin could load it.`,
      );
  }
};

/** Builds that one copy beside the window. */
export const sharedLibraries = (): Plugin => {
  let out = "";
  return {
    name: "tisty-shared-libraries",
    apply: "build",
    configResolved(config) {
      out = resolve(config.root, config.build.outDir, "libraries");
    },
    async closeBundle() {
      await builtInto(out);
    },
  };
};
