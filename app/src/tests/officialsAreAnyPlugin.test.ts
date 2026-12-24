import { readdirSync, readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { describe, expect, it } from "vitest";

const ROOT = resolve(process.cwd(), "..");
const OFFICIALS = readdirSync(join(ROOT, "core-plugins"), { withFileTypes: true })
  .filter((one) => one.isDirectory() && one.name !== "node_modules")
  .map((one) => one.name);
const ONE = `["'\`](?:${OFFICIALS.join("|")})["'\`]`;

// An official may be trusted more, never able to do more: what one needs, any plugin asks for in its manifest. Each
// place that still tells one by its name says here why, and leaves the list with the reason.
const EXCEPTIONS: Readonly<Record<string, string>> = {
  "app/src/plugins/host.ts":
    "names the plugin that draws what the native brain does, and the one whose «New diagram» replaces Tisty's own, while both live",
  "app/src/plugins/nativeBrain.ts":
    "decides which of the two brains draws while the native one lives",
  "app/src/plugins/carrying.ts": "brings what the native brain kept into its plugin, once",
  "app/src/desk.tsx": "opens one brain from either entry while the native one lives",
  "app/src/plugins/SidePluginViews.tsx":
    "marks the entry of the brain that is open while the native one lives",
  "app/src/plugins/captures.ts":
    "puts the plugin's way to capture in the place of Tisty's own while the native one lives",
  "app/src/plugins/MermaidPicker.tsx":
    "offers Tisty's own drawing beside a community one; leaves with the native drawing of diagrams",
  "app/src-tauri/src/plugin_bundled.rs": "the installer carries, updates and puts back these",
  "crates/tisty-plugin/src/bundled.rs":
    "what each did in 1.60.0 before it was a plugin, kept on as it moves",
  "crates/tisty-plugin/src/lib.rs": "no other plugin may take their ids",
  "app/src-tauri/src/answers/document_types.rs": "the index of the native brain, not the plugin",
  "app/src-tauri/src/to_window.rs": "the notice of the native brain, not the plugin",
  "crates/tisty-plugin/src/documents.rs": "the index of the native brain, not the plugin",
};

// The flags of `officialPlugins.ts` say whether a native feature is in the build, and the word ends other names too.
const FLAG = /\b(?:AGENTS|BRAINSTY|SAID_BY)_PLUGIN\b/g;
const CONSTANT = /\b[A-Z][A-Z_]*_PLUGIN\b/;
const COMPARED = new RegExp(
  `(?:\\bid|plugin|owner|record)\\b[\\w.()]*\\s*[!=]==?\\s*${ONE}|${ONE}\\s*[!=]==?`,
);
const KEYED = new RegExp(`["'\`]plugin:(?:${OFFICIALS.join("|")})\\b`);
// The other ids are everyday words of Tisty too; these two name nothing else a plugin's code would say.
const NAMED = /"(?:brain|brainsty|diagrams)"/;

const named = (file: string, line: string): boolean => {
  if (/^\s*(?:\/\/|\/?\*)/.test(line)) return false;
  return file.endsWith(".rs")
    ? COMPARED.test(line) || NAMED.test(line)
    : CONSTANT.test(line.replace(FLAG, "")) || COMPARED.test(line) || KEYED.test(line);
};

const files = (under: string, ending: RegExp): string[] =>
  readdirSync(join(ROOT, under), { recursive: true, withFileTypes: true })
    .filter((one) => one.isFile() && ending.test(one.name) && !/[._]test\./.test(one.name))
    .map((one) => relative(ROOT, join(one.parentPath, one.name)).replace(/\\/g, "/"))
    .filter((file) => !file.startsWith("app/src/tests/"));

const found = [
  ...files("app/src", /\.tsx?$/),
  ...files("app/src-tauri/src", /\.rs$/),
  ...files("crates/tisty-plugin/src", /\.rs$/),
].flatMap((file) =>
  readFileSync(join(ROOT, file), "utf8")
    .split("\n")
    .flatMap((line, at) => (named(file, line) ? [{ file, at: `${file}:${at + 1}` }] : [])),
);

describe("an official is any plugin", () => {
  it("is told apart by its name only where the list says why", () => {
    expect(found.filter(({ file }) => !(file in EXCEPTIONS)).map(({ at }) => at)).toEqual([]);
  });

  it("keeps no exception that nothing needs", () => {
    const needed = new Set(found.map(({ file }) => file));
    expect(Object.keys(EXCEPTIONS).filter((file) => !needed.has(file))).toEqual([]);
  });

  it("sees the ways a name slips in", () => {
    for (const line of [
      "owner.id === BRAIN_PLUGIN",
      'if (plugin.id === "diary") {',
      '"ideas" === record.id',
      '"plugin:ideas/idea": "idea",',
    ])
      expect(named("a.ts", line), line).toBe(true);
    for (const line of [
      'if record.id == "agents" {',
      'matches!(id, "brain")',
      '["diary", "diagrams"]',
    ])
      expect(named("a.rs", line), line).toBe(true);
    for (const line of ["if (AGENTS_PLUGIN) {", '// plugin.id === "diary"', 'kind === "diary"'])
      expect(named("a.ts", line), line).toBe(false);
  });
});
