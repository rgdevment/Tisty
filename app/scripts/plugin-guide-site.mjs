import { DAY, rule, shellOf, YEAR } from "./guide-shell.mjs";

export const SITE = "https://plugins.tisty.app/";
const REPOSITORY = "https://github.com/rgment-dev/Tisty/blob/main/";

export const LANGUAGES = [
  {
    code: "en",
    dir: "",
    start: "Overview",
    topics: "Guide",
    search: "Search",
    near: "Next and previous",
    home: "https://www.tisty.app/",
    meet: "Meet Tisty",
    docs: "Docs",
    docsAt: "https://www.tisty.app/docs/",
    before: "Previous",
    after: "Next",
    name: "EN",
    reading: "Read in English",
    dark: "Light or dark",
    locale: "en_US",
    image: "https://www.tisty.app/tisty-social.png",
    title: "Tisty plugins: create, review and publish your own",
    site: "Tisty Plugins",
    copy: "Copy as Markdown",
    copied: "Copied",
    plain: "View as Markdown",
    whole: "The whole guide in one file",
    menu: "All the pages",
  },
  {
    code: "es",
    dir: "es/",
    start: "Vista general",
    topics: "Guía",
    search: "Buscar",
    near: "Anterior y siguiente",
    home: "https://www.tisty.app/es/",
    meet: "Conoce Tisty",
    docs: "Ayuda",
    docsAt: "https://www.tisty.app/es/ayuda/",
    before: "Anterior",
    after: "Siguiente",
    name: "ES",
    reading: "Leer en español",
    dark: "Claro u oscuro",
    locale: "es_ES",
    image: "https://www.tisty.app/tisty-social-es.png",
    title: "Plugins de Tisty: crea, revisa y publica el tuyo",
    site: "Plugins de Tisty",
    copy: "Copiar en Markdown",
    copied: "Copiado",
    plain: "Ver en Markdown",
    whole: "La guía completa en un archivo",
    menu: "Todas las páginas",
  },
];

// The Markdown twins say what the pages say, so a search engine is sent to the pages alone.
const UNLISTED = ["/*.md\n  X-Robots-Tag: noindex", "/*.txt\n  X-Robots-Tag: noindex"];

export const { headers, mapped, missing, robots, sheetOf } = shellOf({
  at: SITE,
  brand: "Tisty Plugins",
  languages: LANGUAGES,
  files: [rule("/images/*", YEAR), rule("/openrpc.json", DAY), ...UNLISTED],
});

/** The pages both languages have, in the order of guide.json, and the ones still to be written. */
export const laidOut = ({ parts }, files) => {
  const codes = LANGUAGES.map(({ code }) => code);
  const all = parts.flatMap(({ title, pages }) => pages.map((slugs) => ({ part: title, slugs })));
  for (const code of codes) {
    const named = all.map(({ slugs }) => slugs[code]);
    const twice = named.find((slug, at) => named.indexOf(slug) !== at);
    if (twice) throw new Error(`docs/plugins/guide.json names ${code}/${twice} twice`);
    const stray = files[code].filter((slug) => !named.includes(slug));
    if (stray.length) throw new Error(`docs/plugins/guide.json does not say where these go: ${stray.map((slug) => `${code}/${slug}.md`).join(", ")}`);
  }
  const lacking = ({ slugs }) => codes.filter((code) => !files[code].includes(slugs[code]));
  return {
    pages: all.filter((one) => !lacking(one).length),
    waiting: all.flatMap((one) => lacking(one).map((code) => `${code}/${one.slugs[code]}.md`)),
  };
};

const LONGEST = 160;

/** What a search result says of a page: its first words, whole sentences while they fit. */
export const shortened = (said) => {
  const text = said.replace(/\s+/g, " ").trim();
  if (text.length <= LONGEST) return text;
  const whole = text.slice(0, LONGEST).match(/^.*[.!?](?=\s)/)?.[0];
  if (whole && whole.length >= 60) return whole;
  return `${text.slice(0, LONGEST - 1).replace(/[\s,;:]*\s\S*$/, "")}…`;
};

const isElsewhere = (at) => /^[a-z][a-z\d+.-]*:/i.test(at) || at.startsWith("//");

/** Where a link of a page goes: another page, a file of the repository, or null for a page still to be written. */
export const linkedTo = (at, { from, pages, waiting }) => {
  if (isElsewhere(at) || at.startsWith("#")) return at;
  const [path, id] = at.split("#");
  const slug = /^(?:\.\/)?([^/]+)\.md$/.exec(path)?.[1];
  if (slug && waiting.includes(slug)) return null;
  if (slug && pages.includes(slug)) return `${slug === "index" ? "./" : slug}${id ? `#${id}` : ""}`;
  const whole = new URL(at, `repo:///${from}`);
  if (/\/docs\/plugins\//.test(whole.pathname)) throw new Error(`${from} links ${at}, which is no page of the guide`);
  return `${REPOSITORY}${whole.pathname.slice(1)}${whole.hash}`;
};

const ATTRIBUTES = /\s(href|src|id)="([^"]*)"/g;
const unescaped = (said) => said.replace(/&amp;/g, "&").replace(/&quot;/g, '"');

/** The links of the pages that lead nowhere: `files` are the paths that go out, and `html` what each page says. */
export const brokenIn = (files, html) => {
  const has = new Set(files);
  const ids = new Map([...html].map(([path, text]) => [path, new Set([...text.matchAll(ATTRIBUTES)].filter(([, name]) => name === "id").map(([, , id]) => unescaped(id)))]));
  const broken = [];
  for (const [path, text] of html) {
    for (const [, name, raw] of text.matchAll(ATTRIBUTES)) {
      const at = unescaped(raw);
      if (name === "id" || (isElsewhere(at) && !at.startsWith(SITE))) continue;
      const to = new URL(at, new URL(path === "404.html" ? "" : path, SITE));
      const file = decodeURIComponent(to.pathname.slice(1));
      const found = [file, `${file}.html`, `${file}index.html`].find((one) => has.has(one));
      const id = decodeURIComponent(to.hash.slice(1));
      if (!found || (id && ids.has(found) && !ids.get(found).has(id))) broken.push(`${path} → ${at}`);
    }
  }
  return broken;
};

/** What an assistant reads first: every page by its title, as Markdown. */
export const indexOf = (built) => {
  const lines = ["# Tisty Plugins", "", "> How to create, test, review and publish a plugin for Tisty, and the reference of its API.", "", `- [The API as OpenRPC](${SITE}openrpc.json)`, ""];
  for (const language of LANGUAGES) {
    const pages = built.get(language.code);
    lines.push(`## ${language.site} (${language.name})`, "", `- [${language.whole}](${SITE}${language.dir}llms-full.txt)`);
    for (const page of pages) lines.push(`- [${page.title}](${SITE}${language.dir}${page.slug}.md): ${page.said}`);
    lines.push("");
  }
  return lines.join("\n");
};

/** What the page itself runs: its list of pages and the button that copies it. */
export const pageScript = () => {
  const menu = document.querySelector(".topics .menu");
  menu?.addEventListener("click", () => {
    menu.setAttribute("aria-expanded", String(menu.getAttribute("aria-expanded") !== "true"));
  });
  const here = document.querySelector(".topics [aria-current]");
  const list = here?.closest(".topics > ol");
  if (list) list.scrollTop = here.offsetTop - list.offsetTop - list.clientHeight / 3;
  for (const button of document.querySelectorAll("[data-copy]")) {
    const said = button.textContent;
    button.addEventListener("click", async () => {
      try {
        const answer = await fetch(button.dataset.copy);
        if (!answer.ok) throw new Error(String(answer.status));
        await navigator.clipboard.writeText(await answer.text());
        button.textContent = button.dataset.copied;
        setTimeout(() => {
          button.textContent = said;
        }, 2000);
      } catch {
        location.href = button.dataset.copy;
      }
    });
  }
};

/** The button that copies the page for an assistant, and the link to read it as it is written. */
export const handy = (language, slug) =>
  `<div class="handy" data-pagefind-ignore><button type="button" data-copy="${slug}.md" data-copied="${language.copied}">${language.copy}</button><a href="${slug}.md">${language.plain}</a></div>`;

export const SCRIPT = `<script>(${pageScript})()</script>`;
