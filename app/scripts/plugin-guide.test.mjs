import assert from "node:assert/strict";
import { test } from "node:test";
import { JSDOM } from "jsdom";
import { brokenIn, handy, headers, indexOf, LANGUAGES, laidOut, linkedTo, pageScript, sheetOf, shortened } from "./plugin-guide-site.mjs";

const guide = {
  parts: [
    { title: { en: "Start", es: "Empezar" }, pages: [{ en: "index", es: "index" }] },
    { title: { en: "Create", es: "Crear" }, pages: [{ en: "permissions", es: "permisos" }] },
  ],
};
const whole = { en: ["index", "permissions"], es: ["index", "permisos"] };

test("a page goes out once both languages have it", () => {
  assert.deepEqual(laidOut(guide, whole).waiting, []);
  const { pages, waiting } = laidOut(guide, { ...whole, es: ["index"] });
  assert.deepEqual(pages.map(({ slugs }) => slugs.en), ["index"]);
  assert.deepEqual(waiting, ["es/permisos.md"]);
});

test("a file guide.json does not name is told, and so is one it names twice", () => {
  assert.throws(() => laidOut(guide, { ...whole, es: [...whole.es, "pruebas"] }), /es\/pruebas\.md/);
  assert.throws(() => laidOut({ parts: [...guide.parts, guide.parts[1]] }, whole), /names en\/permissions twice/);
});

test("a link goes to the page, to the repository, or nowhere while its page is not written", () => {
  const where = { from: "docs/plugins/es/index.md", pages: ["index", "permisos"], waiting: ["tipos"] };
  assert.equal(linkedTo("permisos.md", where), "permisos");
  assert.equal(linkedTo("permisos.md#niveles", where), "permisos#niveles");
  assert.equal(linkedTo("index.md", where), "./");
  assert.equal(linkedTo("tipos.md#body", where), null);
  assert.equal(linkedTo("#ayuda", where), "#ayuda");
  assert.equal(linkedTo("https://nodejs.org/", where), "https://nodejs.org/");
  assert.equal(linkedTo("../../../SECURITY.md", where), "https://github.com/rgment-dev/Tisty/blob/main/SECURITY.md");
  assert.throws(() => linkedTo("permiso.md", where), /no page of the guide/);
});

test("a search result says whole sentences, and never half a word", () => {
  assert.equal(shortened("Short  and\nplain."), "Short and plain.");
  const first = "A permission authorizes the plugin to read data or perform an action.";
  assert.equal(shortened(`${first} ${"More words come here. ".repeat(1)}${"and then a long one ".repeat(8)}`), `${first} More words come here.`);
  const long = shortened("palabra ".repeat(40));
  assert.ok(long.length <= 160);
  assert.match(long, /palabra…$/);
});

test("a link to a page, a heading or a file that is not there is told", () => {
  const html = new Map([
    ["es/a.html", '<h2 id="categorías">x</h2><a href="b#uno">1</a><a href="./">2</a><a href="/images/x.png">3</a>'],
    ["es/b.html", '<h2 id="uno">x</h2><a href="a#categorías">1</a><a href="../c">2</a><a href="a#otro">3</a><a href="https://nodejs.org/x">4</a>'],
  ]);
  assert.deepEqual(brokenIn(["es/a.html", "es/b.html", "es/index.html", "images/x.png"], html), ["es/b.html → ../c", "es/b.html → a#otro"]);
});

const page = (at, part, slug) => ({ at, part, slug, title: slug, label: slug, subs: [], said: "What it says.", html: "<article></article>", plain: true });
const built = new Map([
  ["en", [page(0, "Start", "index"), page(1, "Create", "permissions"), page(2, "Create", "tests")]],
  ["es", [page(0, "Empezar", "index"), page(1, "Crear", "permisos"), page(2, "Crear", "pruebas")]],
]);

test("the list of pages names each part once, and the page offers its Markdown and its twin", () => {
  const [, spanish] = LANGUAGES;
  const html = sheetOf(built, spanish, built.get("es")[1], { style: "", logo: "logo.svg", font: "" });
  assert.deepEqual([...html.matchAll(/<li class="part">([^<]+)/g)].map(([, said]) => said), ["Empezar", "Crear"]);
  assert.match(html, /<link rel="alternate" type="text\/markdown" href="permisos\.md">/);
  assert.match(html, /hreflang="en" href="https:\/\/plugins\.tisty\.app\/permissions"/);
});

test("the index for assistants points to the Markdown of every page", () => {
  const index = indexOf(built);
  assert.match(index, /\(https:\/\/plugins\.tisty\.app\/permissions\.md\)/);
  assert.match(index, /\(https:\/\/plugins\.tisty\.app\/es\/pruebas\.md\)/);
  assert.match(index, /\(https:\/\/plugins\.tisty\.app\/es\/llms-full\.txt\)/);
});

test("the Markdown twins stay out of a search engine", () => {
  assert.match(headers("logo.svg", built), /\/\*\.md\n {2}X-Robots-Tag: noindex/);
});

test("the copy button goes back to its words however many times it is pressed", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { window } = new JSDOM(handy(LANGUAGES[0], "permissions"));
  const copied = [];
  const fetched = async (at) => ({ ok: true, text: async () => `# ${at}` });
  const navigator = { clipboard: { writeText: async (text) => copied.push(text) } };
  new Function("document", "fetch", "navigator", `(${pageScript})()`)(window.document, fetched, navigator);
  const button = window.document.querySelector("button");
  for (let press = 0; press < 2; press += 1) {
    button.click();
    await new Promise(setImmediate);
    assert.equal(button.textContent, LANGUAGES[0].copied);
  }
  t.mock.timers.tick(2000);
  assert.equal(button.textContent, LANGUAGES[0].copy);
  assert.deepEqual(copied, ["# permissions.md", "# permissions.md"]);
});
