#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import {
  cpSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  realpathSync,
  renameSync,
  writeFileSync,
} from "node:fs";
import { basename, dirname, join, relative, resolve } from "node:path";
import { createInterface } from "node:readline/promises";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const HERE = import.meta.dirname;
// Published, the template travels in here; in the repository of Tisty it is beside.
const TEMPLATE = [join(HERE, "plugin"), join(HERE, "..", "plugin")].find((one) =>
  existsSync(join(one, "manifest.json")),
);
// Published, npm would leave out a file with its own name.
const IGNORE = "gitignore";
const NOT_ITS_OWN = new Set(["node_modules", "package"]);

const LONGEST_NAME = 60;
const NOBODY = "Your name";

const USAGE = `npm create tisty-plugin <folder> [-- --name "My plugin"] [--author "Your name"] [--github you]`;

/// What is wrong with an id, which is the name of the folder, or nothing.
export function amiss(id, { reserved, languages }) {
  if (!/^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/.test(id) || id.length < 3 || id.length > 40) {
    return `"${id}" cannot be the id of a plugin: 3 to 40 lowercase letters, digits and single dashes, with a letter first, as in my-plugin`;
  }
  if (languages.includes(id)) {
    return `"${id}" is a language of code Tisty colours: choose another name for the folder`;
  }
  return reserved.includes(id)
    ? `"${id}" is the id of a plugin of Tisty: choose another name for the folder`
    : null;
}

const spoken = (id) => id[0].toUpperCase() + id.slice(1).replaceAll("-", " ");

function changed(at, pairs) {
  const text = pairs.reduce(
    (all, [was, now]) => {
      if (!all.includes(was))
        throw new Error(`the template no longer says ${was} in ${basename(at)}`);
      return all.replaceAll(was, () => now);
    },
    readFileSync(at, "utf8"),
  );
  writeFileSync(at, text);
}

/// The id of the plugin that goes in this folder, if one can.
function free(folder) {
  const id = basename(folder);
  const wrong = amiss(id, JSON.parse(readFileSync(join(TEMPLATE, "sdk", "rules.json"), "utf8")));
  if (wrong) throw new Error(wrong);
  if (existsSync(folder) && readdirSync(folder).length > 0)
    throw new Error(`${folder} is not empty, and nothing was written`);
  return id;
}

function held(name) {
  const said = name?.trim() || undefined;
  if (said && said.length > LONGEST_NAME)
    throw new Error(
      `"${said.slice(0, 20)}…" is too long: a name has ${LONGEST_NAME} characters at most`,
    );
  return said;
}

/// A plugin that builds and passes its check, in a folder that is not there or is empty.
export function created(folder, { name, author, github }) {
  const id = free(folder);
  const said = (value) => JSON.stringify(value);
  const title = held(name) ?? spoken(id);
  if (github && !/^[A-Za-z0-9-]{1,39}$/.test(github))
    throw new Error(`"${github}" is no user of GitHub: give the name alone, without its page`);
  const by = held(author) ?? NOBODY;
  const page = github ? `https://github.com/${github}` : "https://example.com";

  mkdirSync(dirname(folder), { recursive: true });
  cpSync(TEMPLATE, folder, {
    recursive: true,
    filter: (from) => !NOT_ITS_OWN.has(relative(TEMPLATE, from)),
  });
  if (existsSync(join(folder, IGNORE)))
    renameSync(join(folder, IGNORE), join(folder, ".gitignore"));
  changed(join(folder, "manifest.json"), [
    ['"id": "open-tasks"', `"id": ${said(id)}`],
    ['"name": "Open tasks"', `"name": ${said(title)}`],
    [
      '"name": "Your name", "url": "https://example.com"',
      `"name": ${said(by)}, "url": ${said(page)}`,
    ],
    ['"https://example.com/open-tasks"', said(`${page}/${id}`)],
  ]);
  for (const one of ["package.json", "package-lock.json"])
    changed(join(folder, one), [["tisty-plugin-open-tasks", `tisty-plugin-${id}`]]);
  changed(join(folder, "LICENSE"), [["2026 Your name", `${new Date().getFullYear()} ${by}`]]);
  changed(join(folder, "README.md"), [["# Open tasks\n", `# ${title}\n`]]);
  for (const one of readdirSync(join(folder, "locales"))) {
    const at = join(folder, "locales", one);
    const { name: was } = JSON.parse(readFileSync(at, "utf8"));
    changed(at, [[`"name": ${said(was)}`, `"name": ${said(title)}`]]);
  }
  return { id, title, by, page };
}

const ofGit = (key) =>
  spawnSync("git", ["config", "--get", key], { encoding: "utf8" }).stdout?.trim() || undefined;

async function asked(given) {
  if (!process.stdin.isTTY || (given.name && given.author && given.github)) return given;
  const ask = createInterface({ input: process.stdin, output: process.stdout });
  const one = async (words, otherwise) =>
    (await ask.question(`${words}${otherwise ? ` (${otherwise})` : ""}: `)).trim() || otherwise;
  try {
    return {
      name: given.name ?? (await one("Its name", spoken(given.id))),
      author: given.author ?? (await one("Who makes it", ofGit("user.name"))),
      github: given.github ?? (await one("Your user on GitHub, or nothing to fill it in later")),
    };
  } finally {
    ask.close();
  }
}

async function main() {
  const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: { name: { type: "string" }, author: { type: "string" }, github: { type: "string" } },
  });
  if (positionals.length !== 1) throw new Error(USAGE);
  const folder = resolve(positionals[0]);
  const how = await asked({ ...values, id: free(folder) });
  const { id, title, by } = created(folder, { ...how, author: how.author ?? ofGit("user.name") });
  const left = [
    ...(by === NOBODY ? ["your name, in manifest.json and LICENSE"] : []),
    ...(how.github ? [] : ["your page and your repository, in manifest.json"]),
  ];
  console.log(`
ok ${title} (${id}) is in ${folder}

   cd ${/\s/.test(positionals[0]) ? `"${positionals[0]}"` : positionals[0]}
   git init
   npm install
   npm run check    # it passes as it is: change it from here
${left.length > 0 ? `\nLeft for you: ${left.join("; ")}.` : ""}
What each folder is for is in README.md, and how to write a plugin in sdk/README.md.`);
}

// npm runs it through a link of its own.
if (
  process.argv[1] &&
  realpathSync(fileURLToPath(import.meta.url)) === realpathSync(process.argv[1])
) {
  await main().catch((why) => {
    console.error(`x  ${why.message}`);
    process.exitCode = 1;
  });
}
