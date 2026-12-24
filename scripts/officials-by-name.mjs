import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

export const IDS = ["agents", "brain", "brainsty", "diagrams", "diary", "ideas"];
const ID = `(?:${IDS.join("|")})`;
const QUOTED = `["'\`]${ID}["'\`]`;
const IDENTITY = "(?:\\b(?:id|plugin|pluginId|plugin_id)\\b|\\.(?:id|plugin)\\b)(?:\\(\\))?(?:\\.as_str\\(\\))?";

const DECIDES = [
  new RegExp(`${IDENTITY}\\s*[=!]==?\\s*${QUOTED}`),
  new RegExp(`${QUOTED}\\s*[=!]==?\\s*[\\w.]*${IDENTITY}`),
  new RegExp(`\\b(?:pluginCall|pluginViewKey|plugin_call)\\(\\s*${QUOTED}`),
  new RegExp(`["'\`]plugin:${ID}[/"'\`]`),
  new RegExp(`\\[[^\\]]*${QUOTED}[^\\]]*\\]\\.(?:includes|contains)\\([^)]*${IDENTITY}`),
  new RegExp(`\\bmatches!\\([^,]*${IDENTITY}[^,]*,[^)]*${QUOTED}`),
  new RegExp(`${IDENTITY}\\.starts(?:With|_with)\\(\\s*${QUOTED}`),
  new RegExp(`\\b[A-Z][A-Z0-9_]*(?:\\[|\\.(?:has|get|contains)\\()[^\\])]*\\b(?:plugin|owner|record|manifest)\\.id\\b`),
];

const NAMED = new RegExp(`\\b(?:const|static|let)\\s+([A-Z][A-Z0-9_]*)\\b[^=\\n]*=\\s*${QUOTED}\\s*;`, "g");
const PLUGIN_NAME = /_PLUGIN(?:_ID)?$|^PLUGIN_/;
const LISTED = /\b(?:const|static)\s+[A-Z][A-Z0-9_]*\b[^=\n]*=([^;]*);/g;
const CHOOSES = new RegExp(`\\b(?:match|switch)\\b.*${IDENTITY}`);
const ARM = new RegExp(`^\\s*(?:case\\s+${QUOTED}|${QUOTED}(?:\\s*\\|\\s*${QUOTED})*\\s*=>)`);
const ARMS_WITHIN = 12;
const IDS_THAT_MAKE_A_LIST = 3;
const ONLY_A_PLUGIN = "brainsty";

export const ALLOWED = [
  { file: "crates/tisty-plugin/src/lib.rs", has: "RESERVED_IDS", why: "Trust: no other plugin may carry the id of an official." },
  { file: "crates/tisty-plugin/src/bundled.rs", has: "AS_BEFORE", why: "Trust: an official is granted what 1.60.0 already did without asking." },
  { file: "app/src/ui/WelcomePlugins.tsx", has: "const FIVE", why: "Welcome: the officials it introduces, each with its own words." },
  { file: "app/src-tauri/src/plugin_bundled.rs", has: "OFFICIALS", why: "The installer's package: which copies it carries." },
  { file: "crates/tisty-core/src/tips.rs", has: '"brainsty" =>', why: "Native: the tip for Tisty's brain view, named as a tip and not as a plugin." },
  { file: "app/src/plugins/captures.ts", has: '"plugin:ideas/idea"', why: "Native: the official mode takes the place of Tisty's own until that is removed." },
  { file: "app/src/plugins/captures.ts", has: '"plugin:diary/day"', why: "Native: the official mode takes the place of Tisty's own until that is removed." },
  { file: "app/src/plugins/host.ts", has: 'DIAGRAMS_PLUGIN = "diagrams"', why: "Native: names the plugin that stands in for Tisty's own diagrams." },
  { file: "app/src/plugins/host.ts", has: "plugin.id === DIAGRAMS_PLUGIN", why: "Native: stands in for Tisty's own «New diagram» until that is removed." },
  { file: "app/src/plugins/MermaidPicker.tsx", has: "one.id === DIAGRAMS_PLUGIN", why: "Native: Tisty's own drawing is a choice only while the official is not open." },
  { file: "app/src/plugins/handed.ts", has: "went.includes(DIAGRAMS_PLUGIN)", why: "Native: Tisty's own drawing does not take the place of one the person turned off." },
  { file: "app/src/plugins/handed.ts", has: "id === DIAGRAMS_PLUGIN", why: "Native: Tisty's own drawing goes on only while the official is not open." },
  { file: "app/src/plugins/host.ts", has: 'BRAIN_PLUGIN = "brainsty"', why: "Native: names the plugin that lives beside Tisty's own brain view." },
  { file: "app/src/plugins/host.ts", has: "plugin.id !== BRAIN_PLUGIN", why: "Native: its view stays out of sight until it does all the native one does." },
  { file: "app/src/plugins/host.ts", has: "one.plugin.id === BRAIN_PLUGIN", why: "Native: finds which view takes the place of Tisty's own brain." },
  { file: "app/src/plugins/nativeBrain.ts", has: "pluginViewKey(BRAIN_PLUGIN", why: "Native: whether Tisty's own brain view is still offered." },
  { file: "app/src/plugins/nativeBrain.ts", has: "useWent(BRAIN_PLUGIN)", why: "Native: Tisty's own brain view does not take the place of one the person turned off." },
  { file: "app/src/ui/Stage.tsx", has: "plugin={BRAIN_PLUGIN}", why: "Native: says why it closed where Tisty's own brain view would open." },
  { file: "app/src/plugins/SidePluginViews.tsx", has: "plugin.id === BRAIN_PLUGIN", why: "Native: the side row lights up for the place Tisty's own view had." },
  { file: "app/src/desk.tsx", has: "next.plugin === BRAIN_PLUGIN", why: "Native: opening it behaves as opening Tisty's own brain view." },
  { file: "app/src/plugins/carrying.ts", has: "BRAIN_PLUGIN", why: "Native: copies once what the person chose in Tisty's own brain view." },
];

const isSource = (path) => /^(?:app\/src|app\/src-tauri\/src|crates)\/.+\.(?:rs|tsx?)$/.test(path);
const isTest = (path) => /(?:^|\/)tests?\/|_tests?\.rs$|\.test\.tsx?$|^app\/src\/test/.test(path);

const shipped = (text) => {
  const tests = text.search(/#\[cfg\(test\)\]\s*(?:pub\s+)?mod\s+\w+\s*\{/);
  return tests < 0 ? text : text.slice(0, tests);
};

const linesOf = (text) => shipped(text).split(/\r?\n/);
const isProse = (line) => /^\s*(?:\/\/|\/\*|\*)/.test(line);
const lineAt = (text, index) => text.slice(0, index).split("\n").length;

export const namesOfOfficials = (sources) =>
  new Set(sources.flatMap(({ text }) => [...shipped(text).matchAll(NAMED)].map((found) => found[1]).filter((name) => PLUGIN_NAME.test(name))));

export const decisions = (sources) => {
  const names = namesOfOfficials(sources);
  const used = names.size ? new RegExp(`\\b(?:${[...names].join("|")})\\b`) : null;
  return sources.flatMap(({ path, text }) => {
    const lines = linesOf(text);
    const found = new Set();
    let choosing = 0;
    let importing = false;
    lines.forEach((line, at) => {
      if (isProse(line)) return;
      if (/^\s*(?:import\b|(?:pub\s+)?use\b)/.test(line)) importing = true;
      if (importing) {
        if (line.includes(";")) importing = false;
        return;
      }
      if (DECIDES.some((one) => one.test(line)) || used?.test(line)) found.add(at + 1);
      if (choosing > 0 && ARM.test(line)) found.add(at + 1);
      choosing = CHOOSES.test(line) ? ARMS_WITHIN : choosing - 1;
    });
    const whole = lines.join("\n");
    for (const listed of whole.matchAll(LISTED)) {
      const ids = new Set([...listed[1].matchAll(new RegExp(`["'](${ID})["']`, "g"))].map((one) => one[1]));
      if (ids.size >= IDS_THAT_MAKE_A_LIST && ids.has(ONLY_A_PLUGIN)) found.add(lineAt(whole, listed.index));
    }
    return [...found].sort((a, b) => a - b).map((line) => ({ path, line, said: lines[line - 1].trim() }));
  });
};

export const judged = (hits, allowed) => {
  const covers = (entry, hit) => entry.file === hit.path && hit.said.includes(entry.has);
  return {
    refused: hits.filter((hit) => !allowed.some((entry) => covers(entry, hit))),
    stale: allowed.filter((entry) => !hits.some((hit) => covers(entry, hit))),
  };
};

export const inTree = (root) => {
  const tracked = execFileSync("git", ["ls-files", "app/src", "app/src-tauri/src", "crates"], { cwd: root, encoding: "utf8" });
  const paths = tracked.split(/\r?\n/).filter((path) => isSource(path) && !isTest(path));
  if (paths.length === 0) throw new Error("git named no sources");
  const sources = paths.map((path) => ({ path, text: readFileSync(join(root, path), "utf8") }));
  return judged(decisions(sources), ALLOWED);
};

export const said = ({ refused, stale }) => [
  ...refused.map(({ path, line, said: text }) => `${path}:${line}: decides by the name of an official: ${text}`),
  ...stale.map(({ file, has }) => `${file}: allowed but no longer there: ${has}`),
];

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const wrong = said(inTree(process.cwd()));
  for (const one of wrong) console.log(one);
  process.exitCode = wrong.length ? 1 : 0;
}
