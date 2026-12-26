export const escaped = (said) =>
  said.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

// Pages answers a bare path, and a link ending in .html would cost every click a redirect.
export const href = (slug) => (slug === "index" ? "./" : slug);

const told = (said) => escaped(said).replace(/"/g, "&quot;");

// It only remembers light or dark; every page reads without it.
export const THEME = `<script>(()=>{const r=document.documentElement;r.classList.add("js");let s=null;try{s=localStorage.getItem("tisty-guide-theme")}catch{}r.classList.toggle("dark",s?s==="dark":matchMedia("(prefers-color-scheme: dark)").matches)})()</script>`;

const SWITCH = `(()=>{const d=document.documentElement.classList.toggle('dark');try{localStorage.setItem('tisty-guide-theme',d?'dark':'light')}catch{}})()`;

const MOON = `<svg class="moon" viewBox="0 0 24 24" aria-hidden="true"><path d="M20.985 12.486a9 9 0 1 1-9.473-9.472c.405-.022.617.46.402.803a6 6 0 0 0 8.268 8.268c.344-.215.825-.004.803.401"/></svg>`;

const SUN = `<svg class="sun" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"/></svg>`;

const jsonLd = (said) => `<script type="application/ld+json">${JSON.stringify(said).replace(/</g, "\\u003c")}</script>`;

const TISTY = { "@type": "Organization", name: "Tisty", url: "https://www.tisty.app/" };

// An example shows how a heading looks; it is no section of the guide to outline, link to or find in a search.
export const muted = (document) => {
  for (const shown of document.querySelectorAll(".drawn h1, .drawn h2, .drawn h3, .drawn h4, .drawn h5, .drawn h6")) {
    shown.setAttribute("role", "presentation");
    shown.removeAttribute("id");
  }
};

// A topic opens on a `##` of the whole reference, so on a page of its own every heading moves up a level.
export const raised = (document) => {
  const article = document.querySelector("article");
  const heads = article.querySelectorAll(":scope > h2, :scope > h3, :scope > h4, :scope > h5, :scope > h6");
  for (const head of heads) {
    const above = document.createElement(`h${Number(head.localName[1]) - 1}`);
    for (const { name, value } of head.attributes) above.setAttribute(name, value);
    above.append(...head.childNodes);
    head.replaceWith(above);
  }
};

export const commitsIn = (log) =>
  log
    .trim()
    .split("\n")
    .filter(Boolean)
    .map((line) => {
      const [hash, date] = line.split(" ");
      return { hash, date };
    });

// A topic changed on the oldest revision in the unbroken run that still says the same, so a release that leaves it alone does not pass it off as new.
export const changedOn = (revisions) => {
  const newest = new Map(revisions[0].topics.map((one) => [one.slug, one.body]));
  const dates = new Map();
  const open = new Set(newest.keys());
  for (const { date, topics } of revisions) {
    const said = new Map(topics.map((one) => [one.slug, one.body]));
    for (const slug of [...open]) {
      if (said.get(slug) === newest.get(slug)) dates.set(slug, date);
      else open.delete(slug);
    }
  }
  return dates;
};

// Only where a widget lives: it hears how tall each one is and tells them light or dark.
const HOSTS = `<script>(()=>{const r=document.documentElement;const frames=()=>document.querySelectorAll("iframe.widget");const tell=(w)=>w&&w.postMessage({tisty:"theme",dark:r.classList.contains("dark")},"*");addEventListener("message",(e)=>{if(!e.data||e.data.tisty!=="height")return;for(const f of frames())if(f.contentWindow===e.source){f.style.height=Math.min(Math.max(e.data.h,40),2000)+"px";tell(e.source)}});new MutationObserver(()=>{for(const f of frames())tell(f.contentWindow)}).observe(r,{attributes:true,attributeFilter:["class"]})})()</script>`;

// Search weighs more than a page, so it comes when a reader reaches for the box, and keeps what they already typed.
export const searchOnReach = () => {
  const box = document.querySelector("[data-search]");
  if (!box) return;
  const waiting = box.querySelector("input");
  const landed = (one) =>
    new Promise((done, failed) => {
      one.onload = done;
      one.onerror = failed;
    });
  const load = async () => {
    box.removeEventListener("pointerenter", load);
    box.removeEventListener("focusin", load);
    const sheet = document.createElement("link");
    sheet.rel = "stylesheet";
    sheet.href = "/pagefind/pagefind-ui.css";
    const code = document.createElement("script");
    code.src = "/pagefind/pagefind-ui.js";
    const both = Promise.all([landed(sheet), landed(code)]);
    document.head.append(sheet, code);
    try {
      await both;
      new PagefindUI({ element: box, showSubResults: true, showImages: false, resetStyles: false });
      const field = box.querySelector("input:not(.search-waiting)");
      if (!field) throw new Error("Pagefind drew no box");
      const typed = waiting.value;
      const held = document.activeElement === waiting;
      waiting.remove();
      if (typed) {
        field.value = typed;
        field.dispatchEvent(new Event("input", { bubbles: true }));
      }
      if (held) field.focus();
    } catch {
      box.remove();
    }
  };
  box.addEventListener("pointerenter", load);
  box.addEventListener("focusin", load);
};

const SEARCH = `<script>(${searchOnReach})()</script>`;

// Declarative, not a script: the browser readies a page while the pointer rests on its link.
const AHEAD = `<script type="speculationrules">{"prerender":[{"where":{"selector_matches":".topics a, .near a, .page a[href]:not([href^='http'])"},"eagerness":"moderate"}]}</script>`;

export const YEAR = "public, max-age=31536000, immutable";

export const DAY = "public, max-age=86400";

const SHORT = "public, max-age=300, s-maxage=86400, stale-while-revalidate=3600";

const HTTPS_ONLY = "/*\n  Strict-Transport-Security: max-age=15552000";

// Pages stops at this many rules without a word, and the pages past it would lose their cache.
const MOST_RULES = 100;

export const rule = (path, cache) => `${path}\n  Cache-Control: ${cache}`;

// What dresses a guide's pages, for the site it is told of.
export const shellOf = ({ at: SITE, brand, languages: LANGUAGES, files = [] }) => {
  const address = (language, page) =>
    `${SITE}${language.dir}${page.slug === "index" ? "" : page.slug}`;

  const twinOf = (built, language, page) => {
    const other = LANGUAGES.find((one) => one !== language);
    return { other, twin: built.get(other.code)[page.at] ?? built.get(other.code)[0] };
  };

  const described = (language, page) =>
    jsonLd({
      "@context": "https://schema.org",
      "@type": page.slug === "index" ? "WebSite" : "TechArticle",
      ...(page.slug === "index"
        ? { name: language.site }
        : {
            headline: page.title,
            dateModified: page.changed,
            author: TISTY,
            image: language.image,
          }),
      description: page.said,
      inLanguage: language.code,
      url: address(language, page),
      isPartOf: { "@type": "WebSite", name: language.site, url: `${SITE}${language.dir}` },
      publisher: TISTY,
    });

  const crumbs = (language, page) =>
    page.slug === "index"
      ? ""
      : jsonLd({
          "@context": "https://schema.org",
          "@type": "BreadcrumbList",
          itemListElement: [
            { "@type": "ListItem", position: 1, name: language.site, item: address(language, { slug: "index" }) },
            { "@type": "ListItem", position: 2, name: page.title, item: address(language, page) },
          ],
        });

  const describedAs = (language, slug) => {
    const said = language.said[slug];
    if (!said) throw new Error(`the ${language.code} guide has no description for "${slug}": add one to LANGUAGES in guide-site.mjs`);
    return said;
  };

  const heads = (language, page, title, other, twin) => {
    const here = address(language, page);
    const first = LANGUAGES[0];
    return `<meta name="description" content="${told(page.said)}">
<link rel="canonical" href="${here}">
<link rel="alternate" hreflang="${language.code}" href="${here}">
<link rel="alternate" hreflang="${other.code}" href="${address(other, twin)}">
<link rel="alternate" hreflang="x-default" href="${address(first, language === first ? page : twin)}">
<meta property="og:type" content="${page.slug === "index" ? "website" : "article"}">
<meta property="og:site_name" content="${language.site}">
<meta property="og:title" content="${told(title)}">
<meta property="og:description" content="${told(page.said)}">
<meta property="og:url" content="${here}">
<meta property="og:image" content="${language.image}">
<meta property="og:locale" content="${language.locale}">
<meta property="og:locale:alternate" content="${other.locale}">
<meta name="twitter:card" content="summary_large_image">
${described(language, page)}${crumbs(language, page)}`;
  };

  // Plain HTML with its styles inside and relative links, so the same folder serves the web and the app.
  const sheetOf = (built, language, page, { style, logo, font }) => {
    const { other, twin } = twinOf(built, language, page);
    const pages = built.get(language.code);
    const up = language.dir ? "../" : "";
    const listed = pages
      .map(
        (one, at) =>
          `${one.part && one.part !== pages[at - 1]?.part ? `<li class="part">${escaped(one.part)}</li>` : ""}<li><a href="${href(one.slug)}"${one.slug === page.slug ? ' aria-current="page"' : ""}>${escaped(one.label)}</a>${one.slug === page.slug && one.subs.length ? `<ol class="subs">${one.subs.map((sub) => `<li><a href="#${sub.id}">${escaped(sub.title)}</a></li>`).join("")}</ol>` : ""}</li>`,
      )
      .join("");
    const before = pages[page.at - 1];
    const after = pages[page.at + 1];
    const near = [
      before &&
        `<a rel="prev" href="${href(before.slug)}" title="${language.before}"><span aria-hidden="true">←</span>${escaped(before.label)}</a>`,
      after &&
        `<a rel="next" href="${href(after.slug)}" title="${language.after}">${escaped(after.label)}<span aria-hidden="true">→</span></a>`,
    ]
      .filter(Boolean)
      .join("");
    const title = page.slug === "index" ? language.title : `${page.title} · ${language.site}`;
    return `<!doctype html>
<html lang="${language.code}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="light dark">
<meta name="theme-color" media="(prefers-color-scheme: light)" content="#faf8f4">
<meta name="theme-color" media="(prefers-color-scheme: dark)" content="#0e0d0b">
<title>${escaped(title)}</title>
${heads(language, page, title, other, twin)}
<link rel="icon" href="${up}${logo}" type="image/svg+xml">${page.plain ? `\n<link rel="alternate" type="text/markdown" href="${page.slug}.md">` : ""}
<link rel="preload" href="${font}" as="font" type="font/woff2" crossorigin>
${THEME}
<style>${style}</style>
${AHEAD}
</head>
<body>
<header class="top">
<a class="brand" href="./"><img src="${up}${logo}" alt="" width="30" height="30">${brand}</a>
<a class="docs" href="${language.docsAt}">${language.docs}</a>
<a class="out" href="${language.home}">${language.meet}</a>
<a class="lang" lang="${other.code}" hreflang="${other.code}" title="${other.reading}" href="${language.dir ? "../" : other.dir}${twin.slug === "index" ? "" : twin.slug}">${other.name}</a>
<button class="theme" type="button" aria-label="${language.dark}" title="${language.dark}" onclick="${SWITCH}">${MOON}${SUN}</button>
</header>
<div class="wrap">
<nav class="topics" aria-label="${language.topics}"><div class="search" data-search><input class="search-waiting" type="search" placeholder="${language.search}" aria-label="${language.search}"></div>${language.menu ? `<button class="menu" type="button" aria-expanded="false">${language.menu}</button>` : ""}<ol>${listed}</ol></nav>
<main data-pagefind-body>${page.html}<nav class="near" aria-label="${language.near}" data-pagefind-ignore>${near}</nav></main>
</div>${SEARCH}${page.html.includes('class="widget"') ? HOSTS : ""}
</body>
</html>
`;
  };

  // Without its own page, Pages answers a wrong address with the start page and a 200.
  const missing = ({ style, logo }) => `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Not here · ${brand}</title>
<meta name="robots" content="noindex">
<link rel="icon" href="/${logo}" type="image/svg+xml">
${THEME}
<style>${style}</style>
</head>
<body>
<header class="top"><a class="brand" href="/"><img src="/${logo}" alt="" width="36" height="36">${brand}</a><a class="out" href="https://www.tisty.app/">Meet Tisty</a></header>
<div class="wrap"><main class="page"><h1>Nothing here</h1><p>This page is not part of the guide. <a href="/">Start from the beginning</a> · <a href="/es/" lang="es">Empieza desde el inicio</a></p></main></div>
</body>
</html>
`;

  const mapped = (built) => {
    const urls = LANGUAGES.flatMap((language) =>
      built.get(language.code).map((page) => {
        const { other, twin } = twinOf(built, language, page);
        return `<url><loc>${address(language, page)}</loc>${page.changed ? `<lastmod>${page.changed}</lastmod>` : ""}<xhtml:link rel="alternate" hreflang="${language.code}" href="${address(language, page)}"/><xhtml:link rel="alternate" hreflang="${other.code}" href="${address(other, twin)}"/><xhtml:link rel="alternate" hreflang="x-default" href="${address(LANGUAGES[0], language === LANGUAGES[0] ? page : twin)}"/></url>`;
      }),
    );
    return `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${urls.join("\n")}
</urlset>
`;
  };

  // Each page is named because Pages joins the values of every rule that matches, so `/*` carries only a header no other rule sets.
  const headers = (logo, built) => {
    const rules = [
      HTTPS_ONLY,
      rule(`/${logo}`, YEAR),
      rule("/fonts/*", YEAR),
      ...files,
      ...LANGUAGES.flatMap((language) =>
        built.get(language.code).map((page) => rule(`/${language.dir}${page.slug === "index" ? "" : page.slug}`, SHORT)),
      ),
    ];
    if (rules.length > MOST_RULES)
      throw new Error(`the guide needs ${rules.length} header rules, and Pages applies ${MOST_RULES}`);
    return `${rules.join("\n")}\n`;
  };

  const robots = `User-agent: *\nAllow: /\n\nSitemap: ${SITE}sitemap.xml\n`;

  return { describedAs, headers, mapped, missing, robots, sheetOf };
};
