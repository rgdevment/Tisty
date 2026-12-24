import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, posix } from "node:path";
import { importsIn } from "./deps.mjs";
import { filesIn } from "./reading.mjs";

// What of sdk/ knows nothing of Tisty.
const FOR_UI = ["sdk/draw.ts", "sdk/keys.ts"];
// Who may take from whom. A page joins them all, and nobody takes from a page.
const TAKES = {
  handlers: ["handlers", "api", "core", "words", "sdk"],
  ui: ["ui", "core", "words", ...FOR_UI],
  api: ["api", "core", "sdk"],
  core: ["core"],
  words: ["words"],
};
const LAYERS = Object.keys(TAKES);
const PAGE = [...LAYERS, "sdk"];
const CODE = /\.[cm]?[jt]sx?$/;
const FROM_BRIDGE = /import\s*\{([^}]*)\}\s*from\s*["'][^"']*sdk\/bridge(?:\.ts)?["']/g;
const listed = (names) => names.map((one) => (FOR_UI.includes(one) ? one : `${one}/`)).join(", ");

const layerOf = (path) => {
  const forUi = FOR_UI.find((one) => one === path || one === `${path}.ts`);
  if (forUi) return forUi;
  const [root, layer, ...rest] = path.split("/");
  if (root !== "src") return root;
  return rest.length > 0 || LAYERS.includes(layer) ? layer : "page";
};

const calls = (code) => [...code.matchAll(FROM_BRIDGE)].some(([, names]) => names.split(",").some((one) => /^\s*call\b/.test(one)));

function crossed(folder, name) {
  const from = layerOf(name);
  const takes = from === "page" ? PAGE : TAKES[from];
  if (!takes) return [];
  const code = readFileSync(join(folder, name), "utf8");
  const mayTake = (one) => {
    const to = layerOf(posix.join(posix.dirname(name), one));
    // A page has its own look and pictures beside it.
    return takes.includes(to) || (FOR_UI.includes(to) && takes.includes("sdk")) || (from === "page" && to === "page" && /\.\w+$/.test(one) && !CODE.test(one));
  };
  const asks = from !== "api" && takes.includes("sdk") && calls(code) ? [`${name} takes call from sdk/, which only src/api/ may: give the call a name there`] : [];
  const taken = importsIn(code)
    .filter((one) => one.startsWith(".") && !mayTake(one))
    .map((one) => `${name} takes ${one}, and ${from === "page" ? "a page" : `src/${from}/`} takes only from ${listed(takes)}`);
  return [...asks, ...taken];
}

/// What is out of the place every plugin has for it, or takes from where it may not.
export function disordered(folder, manifest) {
  const src = join(folder, "src");
  if (!existsSync(src)) return [];
  const [folders, files] = [[], []];
  for (const name of readdirSync(src)) (statSync(join(src, name)).isDirectory() ? folders : files).push(name);
  const pages = files.filter((name) => name.endsWith(".html"));
  const opened = JSON.stringify(manifest.contributes ?? {});
  return [
    ...folders.filter((name) => !LAYERS.includes(name)).map((name) => `src/${name}/ is not one of the folders of a plugin: ${listed(LAYERS)}`),
    ...files
      .filter((name) => CODE.test(name) && !pages.includes(name.replace(CODE, ".html")))
      .map((name) => `src/${name} is no page, as there is no src/${name.replace(CODE, ".html")}: put it in ${listed(LAYERS)} as what it does`),
    ...pages.filter((name) => name !== "index.html" && !opened.includes(JSON.stringify(name))).map((name) => `src/${name} is a page that manifest.json never opens`),
    ...filesIn(src)
      .filter((name) => CODE.test(name))
      .flatMap((name) => crossed(folder, `src/${name}`)),
  ];
}
