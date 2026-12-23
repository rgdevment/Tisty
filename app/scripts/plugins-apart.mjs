import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

export const PLUGINS = {
  brainsty: /^(ui\/brainsty\/|ui\/(Brainsty|BrainstyView|SideBrainsty)\.tsx$|ui\/brainstyLoaded\.ts$|brainsty\.ts$)/,
  agents:
    /^(ui\/)?(Agent|Agents|agent|agents|useAgent|Hook|Hooks|hook|Skill|Skills|skill|UserHooks|userHooks|BringHooks|NewHookAsk|HomeSkills|TistySkills|DistroAgents|WelcomeAgents|knownAgents)[A-Za-z]*\.tsx?$/,
  diagrams: /^(diagrams\.ts$|drawing\.ts$|ui\/drawing\/|ui\/(DiagramFinder|DiagramMaking)\.tsx$)/,
  ideas: /^(brainstorm\.ts$|notes\.ts$|ui\/(Notes|FileIdea|IdeaMark)\.tsx$)/,
  diary: /^(diary\.ts$|ui\/(DiaryComposer|DiaryHead|DiaryView)\.tsx$|ui\/(diaryLoaded|diaryPaging)\.ts$)/,
};

// What each plugin keeps in a package of its own: its files name it, and no one else does.
export const PACKAGES = { "tisty-diagrams": "diagrams" };

// The core opens a plugin only here, behind its flag in `officialPlugins.ts`.
export const ENTRIES = new Set([
  "ui/BrainstyView.tsx",
  "ui/SideBrainsty.tsx",
  "ui/AgentsKeeper.tsx",
  "ui/AgentsDropping.tsx",
]);

// A count only goes down: a file of a plugin that stops reaching past app/src/api/ lowers it here.
const PAST_API = {
  "ui/FileIdea.tsx": 1,
  "ui/IdeaMark.tsx": 1,
  "ui/Notes.tsx": 1,
  "ui/drawing/Diagramming.tsx": 4,
  "ui/drawing/exporting.ts": 3,
};

// A count only goes down: a core file that stops leaning on a plugin's insides lowers it here.
const INSIDE_A_PLUGIN = {
  "Quick.tsx": 3,
  "Viewing.tsx": 1,
  "agentsMending.ts": 1,
  "attention.ts": 1,
  "desk.tsx": 2,
  "docMenus.ts": 1,
  "making.ts": 1,
  "ui/AgentGroupRows.tsx": 1,
  "ui/Docs.tsx": 9,
  "ui/Earlier.tsx": 1,
  "ui/EarlierCopies.tsx": 1,
  "ui/FileChoice.tsx": 2,
  "ui/Folder.tsx": 3,
  "ui/HomeSkills.tsx": 1,
  "ui/Keeping.tsx": 1,
  "ui/KeepingPages.tsx": 1,
  "ui/Layers.tsx": 1,
  "ui/MendAsk.tsx": 1,
  "ui/OriginalEntries.tsx": 1,
  "ui/Picking.tsx": 2,
  "ui/RuleCopies.tsx": 1,
  "ui/Sheet.tsx": 2,
  "ui/SideRail.tsx": 1,
  "ui/Sidebar.tsx": 2,
  "ui/Sparkline.tsx": 1,
  "ui/Tree.tsx": 1,
  "ui/WiredRow.tsx": 1,
  "ui/Wiring.tsx": 2,
  "ui/dressing.ts": 2,
  "ui/paging.ts": 1,
  "ui/tableChart.ts": 1,
  "ui/useRestrips.ts": 1,
  "usePapers.ts": 2,
  "usePinned.ts": 1,
};

const src = fileURLToPath(new URL("../src/", import.meta.url));

const filesOf = (folder) =>
  readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    if (entry.name === "node_modules") return [];
    const at = join(folder, entry.name);
    return entry.isDirectory() ? filesOf(at) : /\.tsx?$/.test(entry.name) ? [at] : [];
  });

const FROM = /\b(?:from|import)\s*\(?\s*["']([^"']+)["']/g;

export const pastApiIn = (code) =>
  [...code.matchAll(FROM)].filter(([, from]) => /^@tauri-apps\//.test(from) || /^(\.\.?\/)+core$/.test(from))
    .length;

// The core's, whatever their names say: the protected AGENTS folder, connecting MCP clients, Tisty's own skills, the
// forms and the import Tisty itself opens for a plugin, and the pieces it draws the rows of a plugin with.
export const STAYS_IN_THE_CORE = new Set([
  "agentDocs.ts",
  "agentGroups.ts",
  "agentsDropping.ts",
  "agentsSync.ts",
  "agentsMoving.ts",
  "agentsOffered.ts",
  "agentsAmiss.ts",
  "agentsMending.ts",
  "agentsWelcome.ts",
  "hookBringers.ts",
  "hookWords.ts",
  "knownAgents.ts",
  "skillFolders.ts",
  "skillMaking.ts",
  "userHooks.ts",
  "skillReaders.ts",
  "ui/AgentGroupRows.tsx",
  "ui/AgentWord.tsx",
  "ui/AgentsFirst.tsx",
  "ui/AgentsReview.tsx",
  "ui/BringHooks.tsx",
  "ui/HookTriggerFields.tsx",
  "ui/NewHookAsk.tsx",
  "ui/SkillNew.tsx",
  "ui/SkillWhom.tsx",
  "ui/TistySkills.tsx",
  "ui/WelcomeAgents.tsx",
  "ui/HomeSkills.tsx",
  "ui/SkillReaders.tsx",
  "ui/SkillsShort.tsx",
  "ui/agentRows.ts",
]);

export const pluginOf = (path) =>
  STAYS_IN_THE_CORE.has(path) ? undefined : Object.keys(PLUGINS).find((name) => PLUGINS[name].test(path));

export const amiss = (found, left) => [
  ...Object.entries(found)
    .filter(([path, named]) => named > (left[path] ?? 0))
    .map(
      ([path, named]) =>
        `${path} (${pluginOf(path)}) reaches the core ${named} times past app/src/api/ (allowed ${left[path] ?? 0})`,
    ),
  ...Object.entries(left)
    .filter(([path, allowed]) => (found[path] ?? 0) < allowed)
    .map(([path, allowed]) => `${path} now reaches past app/src/api/ ${found[path] ?? 0} times: lower its count from ${allowed}`),
];

export const packagesIn = (code, path) =>
  [...code.matchAll(FROM)].filter(([, from]) => {
    const owner = PACKAGES[from.split("/")[0]];
    return owner && owner !== pluginOf(path);
  }).length;

const pathOf = (at) => relative(src, at).split(sep).join("/");

const reachedIn = (code, at, exists) =>
  [...code.matchAll(FROM)]
    .map(([, from]) => from)
    .filter((from) => from.startsWith("."))
    .map((from) => pathOf(resolve(dirname(at), from)))
    .map((path) => [`${path}.ts`, `${path}.tsx`, path].find(exists))
    .filter((path) => path && pluginOf(path));

export const insidesIn = (code, at, exists) =>
  reachedIn(code, at, exists).filter((path) => !ENTRIES.has(path)).length;

// An official may leave without the others, so no entry point is open to one: what they share is the core's.
export const othersIn = (code, at, exists) =>
  reachedIn(code, at, exists).filter((path) => pluginOf(path) !== pluginOf(pathOf(at)));

const ofTheWindow = () => filesOf(src).filter((at) => !/[\\/]tests[\\/]/.test(at));

export const crossing = () => {
  const files = ofTheWindow();
  const known = new Set(files.map(pathOf));
  return files.flatMap((at) => {
    const [path, code] = [pathOf(at), readFileSync(at, "utf8")];
    const own = pluginOf(path);
    return [
      ...(packagesIn(code, path) > 0 ? [`${path} names the package of an official plugin, past its own files`] : []),
      ...(own ? othersIn(code, at, (one) => known.has(one)) : []).map(
        (other) => `${path} (${own}) leans on ${other} (${pluginOf(other)}): no official plugin takes another`,
      ),
    ];
  });
};

export const leaning = () => {
  const files = ofTheWindow();
  const known = new Set(files.map(pathOf));
  return Object.fromEntries(
    files
      .filter((at) => !pluginOf(pathOf(at)))
      .map((at) => [pathOf(at), insidesIn(readFileSync(at, "utf8"), at, (path) => known.has(path))])
      .filter(([, named]) => named > 0),
  );
};

export const amissInside = (found, left) => [
  ...Object.entries(found)
    .filter(([path, named]) => named > (left[path] ?? 0))
    .map(
      ([path, named]) =>
        `${path} reaches into an official plugin ${named} times past its entry points (allowed ${left[path] ?? 0})`,
    ),
  ...Object.entries(left)
    .filter(([path, allowed]) => (found[path] ?? 0) < allowed)
    .map(([path, allowed]) => `${path} now reaches into a plugin ${found[path] ?? 0} times: lower its count from ${allowed}`),
];

// The plugins of core-plugins/ take tisty-api alone, which core-plugins/biome.json holds; a relative path it cannot judge stays here.
const plugins = fileURLToPath(new URL("../../core-plugins/", import.meta.url));

export const outsideIn = (code, at, own) =>
  [...code.matchAll(FROM)]
    .map(([, from]) => from)
    .filter((from) => from.startsWith(".") && relative(own, resolve(dirname(at), from)).startsWith(".."));

export const astray = (root = plugins) =>
  existsSync(root)
    ? readdirSync(root, { withFileTypes: true })
        .filter((entry) => entry.isDirectory())
        .flatMap((entry) => {
          const own = join(root, entry.name);
          return filesOf(own).flatMap((at) =>
            outsideIn(readFileSync(at, "utf8"), at, own).map(
              (from) => `${relative(root, at).split(sep).join("/")} reaches ${from}, outside its own folder`,
            ),
          );
        })
    : [];

export const found = () =>
  Object.fromEntries(
    filesOf(src)
      .map((at) => [relative(src, at).split(sep).join("/"), at])
      .filter(([path]) => pluginOf(path))
      .map(([path, at]) => [path, pastApiIn(readFileSync(at, "utf8"))])
      .filter(([, named]) => named > 0),
  );

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const wrong = [...amiss(found(), PAST_API), ...amissInside(leaning(), INSIDE_A_PLUGIN), ...crossing(), ...astray()];
  if (wrong.length > 0) {
    for (const one of wrong) console.error(`x  ${one}`);
    process.exit(1);
  }
  const sum = (counts) => Object.values(counts).reduce((all, named) => all + named, 0);
  console.log(
    `ok ${sum(PAST_API)} imports past app/src/api/ are left in the official plugins, and ${sum(INSIDE_A_PLUGIN)} imports into them past their entry points`,
  );
}
