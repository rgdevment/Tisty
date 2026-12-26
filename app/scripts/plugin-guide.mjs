import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, extname, join, posix, relative, resolve, sep } from "node:path";
import { JSDOM } from "jsdom";
import { app, codeColours, dated, drawDiagrams, drawn, dressedIn, git, printOf, root, vite } from "./guide-press.mjs";
import { amissIn, markedWith, referenceOf, sourcesOf, wordsIn } from "./plugin-reference.mjs";
import { brokenIn, handy, headers, indexOf, LANGUAGES, laidOut, linkedTo, mapped, missing, robots, SCRIPT, sheetOf, shortened, SITE } from "./plugin-guide-site.mjs";

const out = resolve(process.argv[2] ?? join(root, "target", "plugin-guide"));
const from = resolve(process.argv[3] ?? join(root, "docs", "plugins"));

const { coloredAll, iconed, PAGE_CSS: sheet, saidKinds } = await vite.ssrLoadModule("tisty-editor/read");
const { adopt, t } = await vite.ssrLoadModule("/src/locales.ts");

const written = (code) => {
  const folder = join(from, code);
  if (!existsSync(folder)) return [];
  return readdirSync(folder)
    .filter((file) => file.endsWith(".md"))
    .map((file) => file.slice(0, -3));
};

const told = sourcesOf(root);
// What each language says of the API is held to what the API declares, so neither can go out without the other.
const referring = (code) => {
  const words = wordsIn(join(from, "reference", code));
  if (!words) return { pages: new Map(), marks: { groups: "", errors: "", permissions: "" } };
  const amiss = amissIn(told.api, told.rules, words);
  if (amiss.length) throw new Error(`docs/plugins/reference/${code} and the API do not match:\n${amiss.join("\n")}`);
  return referenceOf({ ...told, words, code });
};
const references = Object.fromEntries(LANGUAGES.map(({ code }) => [code, referring(code)]));
const files = Object.fromEntries(LANGUAGES.map(({ code }) => [code, [...written(code), ...references[code].pages.keys()]]));
const { pages, waiting } = laidOut(JSON.parse(readFileSync(join(root, "docs", "plugins", "guide.json"), "utf8")), files);
const lacking = (what) => {
  const said = `the guide still lacks ${what}`;
  if (process.env.GUIDE_WHOLE === "required") throw new Error(`${said}, and it must go out whole`);
  console.warn(said);
};
if (waiting.length) lacking(waiting.join(", "));

rmSync(out, { recursive: true, force: true });
mkdirSync(join(out, "images"), { recursive: true });

// Each picture goes out under a name that changes with it, so a browser may keep it for a year.
const pictured = (at, page) => {
  const bytes = readFileSync(resolve(dirname(page), at));
  const ending = extname(at);
  const name = `${posix.basename(at, ending)}.${printOf(bytes)}${ending}`;
  writeFileSync(join(out, "images", name), bytes);
  return `/images/${name}`;
};

const API = join(root, "npm", "create-plugin", "template", "sdk", "api.d.ts");
const lastChanged = (paths) => (dated && from.startsWith(root) ? git("log", "-1", "--format=%cs", "--", ...paths).trim() || undefined : undefined);

const build = async (language) => {
  const { code } = language;
  adopt(code);
  const { pages: made, marks } = references[code];
  const sheets = pages.map(({ part, slugs }) => {
    const slug = slugs[code];
    const path = join(from, code, `${slug}.md`);
    const text = made.get(slug) ?? markedWith(readFileSync(path, "utf8").replaceAll("\r\n", "\n"), marks);
    return { part: part[code], slug, path, text, sources: made.has(slug) ? [join(from, "reference", code), API] : [path] };
  });
  const known = sheets.map(({ slug }) => slug);
  const late = waiting.map((one) => one.split("/")).flatMap(([other, name]) => (other === code ? [name.slice(0, -3)] : []));
  const lateHere = [...late, ...files[code].filter((slug) => !known.includes(slug))];
  const articles = drawn(sheets.map(({ text }) => text)).map((html) => new JSDOM(`<article class="page">${html}</article>`).window.document);
  return Promise.all(
    sheets.map(async ({ part, slug, path, text, sources }, at) => {
      const page = articles[at];
      let plain = text;
      for (const picture of page.querySelectorAll("img[src]")) {
        const as = picture.getAttribute("src");
        if (/^https:/.test(as)) continue;
        if (!existsSync(resolve(dirname(path), as))) {
          lacking(`the picture ${as}, which ${slug} shows`);
          picture.remove();
          continue;
        }
        const name = pictured(as, path);
        picture.setAttribute("src", name);
        plain = plain.replaceAll(`](${as})`, `](${new URL(name, SITE)})`);
      }
      for (const link of page.querySelectorAll("a[href]")) {
        const as = link.getAttribute("href");
        const to = linkedTo(as, { from: `docs/plugins/${code}/${relative(join(from, code), path).replaceAll(sep, "/")}`, pages: known, waiting: lateHere });
        if (to === null) link.replaceWith(...link.childNodes);
        else link.setAttribute("href", to);
        if (to?.startsWith("https:")) plain = plain.replaceAll(`](${as})`, `](${to})`);
      }
      saidKinds(page, (kind) => t(`said${kind}`));
      await iconed(page);
      await coloredAll(page);
      for (const one of page.querySelectorAll("[data-at]")) one.removeAttribute("data-at");
      const title = page.querySelector("h1")?.textContent;
      const opening = page.querySelector("article > p")?.textContent;
      if (!title || !opening) throw new Error(`${path} needs a title and a paragraph that says what it is about`);
      const html = page.querySelector("article").outerHTML;
      const subs = Array.from(page.querySelectorAll("article > h2[id]"), (head) => ({ id: head.id, title: head.textContent }));
      return { at, part, slug, title, label: slug === "index" ? language.start : title, subs, said: shortened(opening), changed: lastChanged(sources), html, plain };
    }),
  );
};

// One language at a time, since the window's words follow the language adopted last.
const built = new Map();
for (const language of LANGUAGES) built.set(language.code, await build(language));
await vite.close();
const [first, second] = LANGUAGES.map(({ code }) => built.get(code));
const uneven = first.filter((page, at) => page.subs.length !== second[at].subs.length);
if (uneven.length) throw new Error(`these pages do not have the same sections in both languages: ${uneven.map(({ at }) => `${first[at].slug} and ${second[at].slug}`).join(", ")}`);
const look = dressedIn(out, sheet, `${codeColours()}\n${readFileSync(join(app, "scripts", "plugin-guide.css"), "utf8")}`);
await drawDiagrams([...built.values()].flat(), out, look.style);

const html = new Map();
const plain = new Map();
for (const language of LANGUAGES) {
  const all = built.get(language.code);
  for (const page of all) {
    page.html = `${handy(language, page.slug)}${page.html}${SCRIPT}`;
    html.set(`${language.dir}${page.slug}.html`, sheetOf(built, language, page, look));
    plain.set(`${language.dir}${page.slug}.md`, page.plain);
  }
  plain.set(`${language.dir}llms-full.txt`, all.map((page) => page.plain.trim()).join("\n\n---\n\n"));
}
html.set("404.html", missing(look));
plain.set("openrpc.json", readFileSync(join(root, "packages", "tisty-api", "contract", "openrpc.json"), "utf8"));
plain.set("_headers", headers(look.logo, built));
plain.set("sitemap.xml", mapped(built));
plain.set("robots.txt", robots);
plain.set("llms.txt", indexOf(built));
for (const [path, text] of [...html, ...plain]) {
  mkdirSync(dirname(join(out, path)), { recursive: true });
  writeFileSync(join(out, path), text);
}

if (built.get("en").some(({ slug }) => slug === "index")) {
  const all = readdirSync(out, { recursive: true }).map((path) => path.replaceAll(sep, "/"));
  const broken = brokenIn(all, html);
  if (broken.length) throw new Error(`links that lead nowhere:\n${broken.join("\n")}`);
}
console.log(`the plugin guide is in ${out}, ${pages.length} pages in each language, from ${relative(app, from)}`);
