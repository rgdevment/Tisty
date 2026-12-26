import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { JSDOM } from "jsdom";
import { build as bundled, createServer } from "vite";
import { drawnInChrome } from "./chrome.mjs";

export const app = resolve(dirname(fileURLToPath(import.meta.url)), "..");
export const root = resolve(app, "..");

// The window's own code dresses the page, so it is loaded the way the window loads it.
const window = new JSDOM("").window;
globalThis.window = window;
globalThis.document = window.document;
export const vite = await createServer({
  root: app,
  appType: "custom",
  logLevel: "error",
  server: { middlewareMode: true, hmr: false },
});

export const example = (name, asked) =>
  JSON.parse(
    execFileSync("cargo", ["run", "-q", "-p", "tisty-markdown", "--example", name], {
      cwd: root,
      input: JSON.stringify(asked),
      maxBuffer: 256 * 1024 * 1024,
    }).toString(),
  );

export const drawn = (texts) => example("drawn", texts);

export const git = (...args) => execFileSync("git", args, { cwd: root, maxBuffer: 16 * 1024 * 1024, stdio: "pipe" }).toString();

// A shallow clone or an archive cannot say when a topic changed, and a wrong date is worse than none.
const wholeHistory = () => {
  try {
    return git("rev-parse", "--is-shallow-repository").trim() === "false";
  } catch {
    return false;
  }
};
export const dated = wholeHistory();
if (!dated) {
  // What goes live must not lose its dates to a checkout nobody meant to be shallow.
  if (process.env.GUIDE_DATES === "required") throw new Error("this checkout has no whole git history, and this guide must go out with its dates");
  console.warn("no whole git history here, so the guide's pages go out without dates");
}

const DRAWER = ".drawer";

const waitingIn = (document) => [...document.querySelectorAll("figure.diagram > pre > code")];

const sheetFor = (document, look, svg) => {
  const sheet = document.createElement("div");
  sheet.className = "diagram-sheet";
  sheet.dataset.look = look;
  // The example's source, written beside it, is what a search should find.
  sheet.setAttribute("data-pagefind-ignore", "");
  sheet.innerHTML = svg;
  // A Gantt chart marks the day it was drawn, which on a page kept for months would pass for today.
  for (const today of sheet.querySelectorAll("g.today")) today.remove();
  return sheet;
};

// Each diagram goes into its page finished, in each look, so a reader downloads no drawing code.
export const drawDiagrams = async (pages, files, style) => {
  const held = pages
    .map((one) => ({ one, document: new JSDOM(one.html).window.document }))
    .filter(({ document }) => document.querySelector("figure.diagram"));
  if (!held.length) return;
  await bundled({
    root: app,
    configFile: false,
    logLevel: "error",
    build: {
      outDir: join(files, DRAWER),
      emptyOutDir: true,
      lib: { entry: join(app, "src", "guide", "diagramming.ts"), formats: ["es"], fileName: () => "drawer.js" },
    },
  });
  const sources = [...new Set(held.flatMap(({ document }) => waitingIn(document).map((code) => code.textContent)))];
  const answer = await drawnInChrome(
    sources,
    files,
    `<!doctype html><html><head><meta charset="utf-8"><style>${style}</style></head><body><script type="module">import("/${DRAWER}/drawer.js").then((one)=>one.drawAll()).catch((error)=>fetch("/failed",{method:"POST",body:String(error?.stack??error)}))</script></body></html>`,
    "the guide's diagrams",
  );
  const drawings = new Map(answer.map((one) => [one.source, one]));
  rmSync(join(files, DRAWER), { recursive: true });
  const unreadable = sources.filter((one) => !drawings.get(one)?.light || !drawings.get(one)?.dark);
  if (unreadable.length) throw new Error(`diagrams that draw nothing:\n${unreadable.join("\n---\n")}`);
  for (const { one, document } of held) {
    for (const code of waitingIn(document)) {
      const figure = code.closest("figure");
      const { light, dark } = drawings.get(code.textContent);
      figure.replaceChildren(sheetFor(document, "light", light), sheetFor(document, "dark", dark));
      figure.classList.add("drawn");
    }
    // Nothing draws them later, so a figure this missed would reach the reader as its source.
    if (document.querySelector("figure.diagram:not(.drawn)")) throw new Error(`a diagram on ${one.slug} was not drawn`);
    one.html = document.querySelector("article").outerHTML;
  }
};

const index = readFileSync(join(app, "src", "index.css"), "utf8");
const light = /:root\s*\{[^}]*\}/.exec(index)[0];
const dark = /\[data-theme="dark"\]\s*\{([^}]*)\}/.exec(index)[1];

export const printOf = (bytes) => createHash("sha256").update(bytes).digest("hex").slice(0, 10);
const fromApp = createRequire(join(app, "package.json"));
const facesIn = (out) => ["inter", "space-grotesk", "jetbrains-mono"].flatMap((name) => {
  const from = dirname(fromApp.resolve(`@fontsource-variable/${name}/wght.css`));
  const sheet = readFileSync(join(from, "wght.css"), "utf8");
  return [...sheet.matchAll(/\/\* [\w-]+-latin(?:-ext)?-wght-normal \*\/\s*(@font-face\s*\{[^}]*\})/g)].map(([, face]) => {
    const file = /url\(\.\/files\/([^)]+)\)/.exec(face)[1];
    const bytes = readFileSync(join(from, "files", file));
    const named = file.replace(".woff2", `.${printOf(bytes)}.woff2`);
    mkdirSync(join(out, "fonts"), { recursive: true });
    writeFileSync(join(out, "fonts", named), bytes);
    return face.replace(`./files/${file}`, `/fonts/${named}`);
  });
});

/** The colours of a block of code, light and dark, as the window has them. */
export const codeColours = () => {
  const from = join(root, "packages", "tisty-sheet", "src");
  const tokens = readFileSync(join(from, "tokens.css"), "utf8");
  const [day, night] = tokens.split('[data-theme="dark"]').map((part) => (part.match(/--tisty-hue-\w+:[^;]+;/g) ?? []).join(""));
  if (!day || !night) throw new Error("tokens.css has no --tisty-hue-* for the light or for the dark");
  return `:root{${day}}\nhtml.dark{${night}}\n${readFileSync(join(from, "code.css"), "utf8")}`;
};

// The fonts and the logo go into the folder, and what every page wears comes back.
export const dressedIn = (out, sheet, own = "") => {
  const faces = facesIn(out).join("\n");
  const appLight = /\{([^}]*)\}/.exec(light)[1];
  const css = `${faces}
${light}
html.dark{${dark}}
${sheet}
${readFileSync(join(app, "scripts", "guide.css"), "utf8")}
figure.example,figure.widget{${appLight}}
html.dark figure.example,html.dark figure.widget{${dark}}
${own}`;
  const mark = readFileSync(join(root, "assets", "icons", "tisty-light.svg"));
  const logoName = `tisty-light.${printOf(mark)}.svg`;
  const font = faces.match(/\/fonts\/inter-latin-wght-normal\.[^)]+/)[0];
  writeFileSync(join(out, logoName), mark);
  return { style: css, logo: logoName, font };
};
