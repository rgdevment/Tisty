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
const BRIDGE = String.raw`["'][^"']*sdk\/bridge(?:\.[cm]?[jt]s)?["']`;
const FROM_BRIDGE = new RegExp(String.raw`\b(import|export)\s*(\*(?:\s*as\s+[\w$]+)?|\{[^}]*\})\s*from\s*${BRIDGE}`, "g");
const LATER_BRIDGE = new RegExp(String.raw`\bimport\s*\(\s*${BRIDGE}`);
const COMMENTS = /\/\*[\s\S]*?\*\/|\/\/.*$/gm;
const DRAWS = /^(?:react|react-dom|preact|solid-js|svelte|vue)(?:\/|$)/;
const listed = (names) => names.map((one) => (FOR_UI.includes(one) ? one : `${one}/`)).join(", ");

const layerOf = (path) => {
  const forUi = FOR_UI.find((one) => one === path || one === `${path}.ts`);
  if (forUi) return forUi;
  const [root, layer, ...rest] = path.split("/");
  if (root !== "src") return root;
  return rest.length > 0 || LAYERS.includes(layer) ? layer : "page";
};

const hasCall = (names) => names.startsWith("*") || names.slice(1, -1).split(",").some((one) => /^\s*call\b/.test(one));

function callTaken(name, from, code) {
  const taken = [...code.matchAll(FROM_BRIDGE)].filter(([, , names]) => hasCall(names));
  const wrong = [];
  if (from !== "api" && (LATER_BRIDGE.test(code) || taken.some(([, how]) => how === "import"))) wrong.push(`${name} takes call from sdk/, which only src/api/ may: give the call a name there`);
  if (taken.some(([, how]) => how === "export")) wrong.push(`${name} hands on call from sdk/, and then anyone could take it: give the call a name in src/api/`);
  return wrong;
}

// A name the file gives to something of its own is not the page's: a rule may well read a document of Tisty.
const isPages = (code, name) =>
  new RegExp(String.raw`(?<![.\w$])${name}\.[\w$]`).test(code) && !new RegExp(String.raw`(?:\b(?:const|let|var)\s+|[({[,]\s*)${name}\s*(?:[,:;}\]=?]|\)\s*=>|of\b)`).test(code);

function screenIn(name, code) {
  const said = code.replace(COMMENTS, "");
  return [...["document", "window"].filter((one) => isPages(said, one)), ...importsIn(said).filter((one) => DRAWS.test(one))].map(
    (one) => `${name} takes ${one}, and src/core/ knows nothing of the screen: a value in, a value out`,
  );
}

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
  const asks = takes.includes("sdk") ? callTaken(name, from, code) : [];
  const screen = from === "core" ? screenIn(name, code) : [];
  const taken = importsIn(code)
    .filter((one) => one.startsWith(".") && !mayTake(one))
    .map((one) => `${name} takes ${one}, and ${from === "page" ? "a page" : `src/${from}/`} takes only from ${listed(takes)}`);
  return [...asks, ...screen, ...taken];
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
