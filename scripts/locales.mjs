// Checks locales/ against the translation standard. From the repo root: `npm run locales`, or `npm run locales -- --lang fr` for one language.
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

export const REFERENCE = "en";
export const GROUPS = ["app", "shell"];
const PLURAL_FORMS = ["zero", "one", "two", "few", "many", "other"];
const MISSING_SHOWN = 5;

export const BCP47 = /^[a-z]{2,3}(-[A-Z][a-z]{3})?(-([A-Z]{2}|\d{3}))?$/;
const VARIABLE = /\{\{\s*([^{}]*?)\s*\}\}/g;
const SINGLE_BRACES = /(?<!\{)\{\s*[A-Za-z_][\w.]*\s*\}(?!\})/;

const isObject = (value) => value !== null && typeof value === "object" && !Array.isArray(value);
const isDir = (path) => existsSync(path) && statSync(path).isDirectory();
const isFile = (path) => existsSync(path) && statSync(path).isFile();
const listDir = (dir) => (isDir(dir) ? readdirSync(dir).sort() : []);
const variablesOf = (text) => new Set([...text.matchAll(VARIABLE)].map((found) => found[1]));
const braced = (names) => names.sort().map((name) => `{{${name}}}`).join(", ");

const pluralOf = (key) => {
  const cut = key.lastIndexOf("_");
  const form = key.slice(cut + 1);
  return cut > 0 && PLURAL_FORMS.includes(form) ? { base: key.slice(0, cut), form } : null;
};

const lineOfKey = (raw, key, from = 1) => {
  const needle = JSON.stringify(key);
  const lines = raw.split(/\r?\n/);
  const found = lines.findIndex((line, index) => {
    if (index + 1 < from) return false;
    const at = line.indexOf(needle);
    return at !== -1 && /^\s*:/.test(line.slice(at + needle.length));
  });
  return found === -1 ? null : found + 1;
};

const lineOfParseError = (raw, error) => {
  const direct = error.message.match(/line (\d+)/);
  if (direct) return Number(direct[1]);
  const position = error.message.match(/position (\d+)/);
  return position ? raw.slice(0, Number(position[1])).split("\n").length : null;
};

// JSON.parse keeps the last of a repeated key without a word, so the text itself is read. It must already be valid JSON.
const repeatedKeys = (raw) => {
  const found = [];
  const open = [];
  let last = null;
  let at = 0;
  for (const { 0: token, index } of raw.matchAll(/"(?:\\.|[^"\\])*"|[{}[\]:,]/g)) {
    if (token === "{" || token === "[") {
      const prefix = last === null ? (open.at(-1)?.prefix ?? "") : `${open.at(-1).prefix}${last}.`;
      open.push({ prefix, keys: new Set() });
      last = null;
    } else if (token === "}" || token === "]") open.pop();
    else if (token === ",") last = null;
    else if (token === ":") {
      const { prefix, keys } = open.at(-1);
      if (keys.has(last)) found.push({ key: prefix + last, line: raw.slice(0, at).split("\n").length });
      keys.add(last);
    } else {
      last = JSON.parse(token);
      at = index;
    }
  }
  return found;
};

export const referenceFiles = (base) =>
  GROUPS.flatMap((group) => listDir(join(base, REFERENCE, group)).filter((file) => file.endsWith(".json") && isFile(join(base, REFERENCE, group, file))).map((file) => `${group}/${file}`));

export const invalidCode = (code) =>
  `"${code}" is not a valid language code. Use a code like fr, es-CL, pt-BR or zh-Hant: lowercase language, then an optional script with a capital first letter (Hant) or a region in capitals (BR), joined by dashes.`;

const describe = (value) => {
  if (Array.isArray(value)) return "a list";
  return value === null ? "empty" : `a ${typeof value}`;
};

export const check = (localesDir, { lang = null, label = "locales" } = {}) => {
  const base = resolve(localesDir);
  const problems = Object.create(null);
  const note = (folder, kind, shown, line, text) => {
    problems[folder] ??= { errors: [], warnings: [] };
    problems[folder][kind].push(`${shown}${line ? ` line ${line}` : ""}: ${text}`);
  };

  const readJson = (folder, path, shown) => {
    const raw = readFileSync(path, "utf8").replace(/^﻿/, "");
    try {
      const data = JSON.parse(raw);
      for (const { key, line } of repeatedKeys(raw))
        note(folder, "errors", shown, line, `"${key}" is written twice, so only the last one is used. Remove one, or give it another key.`);
      return { raw, data };
    } catch (error) {
      const reason = error.message.replace(/\s*\(line.*$/, "");
      note(folder, "errors", shown, lineOfParseError(raw, error), `this is not valid JSON (${reason}). Look for a missing comma, quote or bracket near here.`);
      return null;
    }
  };

  const readTexts = (folder, path, shown) => {
    const file = readJson(folder, path, shown);
    if (!file) return null;
    if (!isObject(file.data)) {
      note(folder, "errors", shown, 1, 'the file must hold one { } object of "key": "text" pairs.');
      return null;
    }
    const texts = Object.create(null);
    const lines = Object.create(null);
    const walk = (group, prefix, start) => {
      let cursor = start;
      for (const [name, value] of Object.entries(group)) {
        const key = prefix + name;
        cursor = lineOfKey(file.raw, name, cursor) ?? cursor;
        if (typeof value === "string") {
          texts[key] = value;
          lines[key] = cursor;
        } else if (isObject(value)) walk(value, `${key}.`, cursor);
        else note(folder, "errors", shown, cursor, `"${key}" must be plain text between double quotes, not ${describe(value)}.`);
      }
    };
    walk(file.data, "", 1);
    return { raw: file.raw, texts, lines };
  };

  const checkMeta = (folder) => {
    const shown = `${label}/${folder}`;
    const path = join(base, folder, "meta.json");
    if (!isFile(path)) return note(folder, "errors", shown, null, "meta.json is missing. Copy it from the English folder and change the name to the language's own name.");
    const meta = readJson(folder, path, `${shown}/meta.json`);
    if (meta && !(isObject(meta.data) && typeof meta.data.name === "string" && meta.data.name.trim()))
      note(folder, "errors", `${shown}/meta.json`, null, 'there is no "name". Add the language written in its own words, like "name": "Français".');
  };

  const folders = listDir(base).filter((name) => isDir(join(base, name)) && !name.startsWith("."));
  if (!folders.includes(REFERENCE)) {
    note(REFERENCE, "errors", `${label}/${REFERENCE}`, null, "the English folder is missing. It is the reference every other language is checked against.");
    return { errors: problems[REFERENCE].errors, warnings: [], coverage: {} };
  }
  if (lang && !folders.includes(lang)) {
    note(lang, "errors", `${label}/${lang}`, null, `there is no folder for the language "${lang}".`);
    return { errors: problems[lang].errors, warnings: [], coverage: {} };
  }

  const refFiles = referenceFiles(base);
  const loaded = Object.create(null);

  const load = (folder) => {
    loaded[folder] = {};
    for (const file of refFiles) {
      const path = join(base, folder, file);
      loaded[folder][file] = isFile(path) ? readTexts(folder, path, `${label}/${folder}/${file}`) : null;
    }
  };

  const refTexts = (file) => loaded[REFERENCE][file]?.texts;

  const checkVariables = (folder, shown, file, key, text, line) => {
    const plural = pluralOf(key);
    const english = refTexts(file);
    const wanted = variablesOf(english[key] ?? english[`${plural?.base}_other`]);
    const found = variablesOf(text);
    if (plural && plural.form !== "other") {
      wanted.delete("count");
      found.delete("count");
    }
    const missing = [...wanted].filter((name) => !found.has(name));
    const extra = [...found].filter((name) => !wanted.has(name));
    if (missing.length === 1 && extra.length === 1) {
      note(folder, "errors", shown, line, `the text uses ${braced(extra)}, but English uses ${braced(missing)}. Copy the word between the double braces exactly.`);
      return;
    }
    if (missing.length) note(folder, "errors", shown, line, `the text of "${key}" is missing ${braced(missing)}, which English uses. Keep every word between double braces exactly as in English.`);
    if (extra.length) note(folder, "errors", shown, line, `the text of "${key}" uses ${braced(extra)}, which English does not have. Remove it, or copy the word exactly from English.`);
  };

  const checkFile = (folder, file) => {
    const shown = `${label}/${folder}/${file}`;
    const read = loaded[folder][file];
    if (!read || !refTexts(file)) return;
    const english = refTexts(file);
    for (const [key, text] of Object.entries(read.texts)) {
      const line = read.lines[key];
      const plural = pluralOf(key);
      const known = english[key] !== undefined || (plural && english[`${plural.base}_other`] !== undefined);
      if (!known) {
        note(folder, "errors", shown, line, `"${key}" does not exist in English, so the app would never use it. Check the spelling of the key, or remove the line.`);
        continue;
      }
      checkVariables(folder, shown, file, key, text, line);
      if (SINGLE_BRACES.test(text)) note(folder, "errors", shown, line, `the text of "${key}" uses single braces. Variables are written with double braces, like {{name}}.`);
    }
  };

  const checkFolder = (folder) => {
    checkMeta(folder);
    for (const group of GROUPS)
      for (const entry of listDir(join(base, folder, group)))
        if (!refFiles.includes(`${group}/${entry}`))
          note(folder, "errors", `${label}/${folder}/${group}/${entry}`, null, "this file does not exist in English. Remove it, or ask for it to be added to English first.");
    for (const file of refFiles) {
      if (!isFile(join(base, folder, file)))
        note(folder, "errors", `${label}/${folder}/${file}`, null, `this file is missing. Every language needs it: copy it from ${label}/${REFERENCE}/${file}. A regional variant may leave it as {}.`);
      checkFile(folder, file);
    }
    if (!BCP47.test(folder))
      note(folder, "errors", `${label}/${folder}`, null, invalidCode(folder));
  };

  const parentsOf = (folder) => {
    const chain = [];
    for (let at = folder; at.includes("-"); ) {
      at = at.slice(0, at.lastIndexOf("-"));
      if (folders.includes(at)) chain.push(at);
    }
    return chain;
  };

  const coverageOf = (folder) => {
    const parents = parentsOf(folder);
    const perFile = refFiles.filter(refTexts).map((file) => {
      const keys = Object.keys(refTexts(file));
      const sources = [folder, ...parents].map((name) => loaded[name][file]?.texts ?? {});
      const left = keys.filter((key) => !sources.some((texts) => key in texts || (pluralOf(key) && `${pluralOf(key).base}_other` in texts)));
      return { file, total: keys.length, done: keys.length - left.length, left };
    });
    const sum = (field) => perFile.reduce((all, one) => all + one[field], 0);
    return { percent: percentOf(sum("done"), sum("total")), done: sum("done"), total: sum("total"), files: perFile, parents };
  };

  const percentOf = (done, total) => (total ? Math.floor((done / total) * 100) : 100);

  for (const folder of folders) load(folder);
  const toCheck = lang ? [lang] : folders;
  for (const folder of toCheck) checkFolder(folder);
  if (lang && lang !== REFERENCE) {
    problems[lang] ??= { errors: [], warnings: [] };
    problems[lang].errors.push(...(problems[REFERENCE]?.errors ?? []));
  }

  const coverage = Object.create(null);
  for (const folder of toCheck.filter((name) => name !== REFERENCE)) {
    coverage[folder] = coverageOf(folder);
    const { files, parents } = coverage[folder];
    for (const { file, total, done, left } of files) {
      if (!left.length) continue;
      const shownKeys = left.slice(0, MISSING_SHOWN).join(", ");
      const more = left.length > MISSING_SHOWN ? `, and ${left.length - MISSING_SHOWN} more` : "";
      const fallback = parents.length ? `the ${parents[0]} text or English` : "the English text";
      note(folder, "warnings", `${label}/${folder}/${file}`, null, `${percentOf(done, total)}% translated (${done} of ${total}). Not translated yet: ${shownKeys}${more}. Until then the app shows ${fallback}.`);
    }
  }

  const collect = (kind) => toCheck.flatMap((folder) => problems[folder]?.[kind] ?? []);
  return { errors: collect("errors"), warnings: collect("warnings"), coverage };
};

export const report = ({ errors, warnings, coverage }) => {
  const lines = Object.entries(coverage)
    .sort(([one], [other]) => one.localeCompare(other))
    .map(([folder, { percent, done, total }]) => `${folder}: ${percent}% translated (${done} of ${total} texts)`);
  if (warnings.length) lines.push("", `Warnings (${warnings.length}). These do not stop anything:`, ...warnings.map((line) => `  ${line}`));
  if (errors.length) lines.push("", `Errors (${errors.length}). These must be fixed:`, ...errors.map((line) => `  ${line}`));
  else lines.push("", "No errors in the translations.");
  return lines.join("\n");
};

const main = () => {
  const args = process.argv.slice(2);
  const valueOf = (flag) => {
    const at = args.indexOf(flag);
    if (at === -1) return null;
    if (!args[at + 1] || args[at + 1].startsWith("--")) {
      console.error(`${flag} needs a value, like: npm run locales -- ${flag} ${flag === "--lang" ? "fr" : "some/folder"}`);
      process.exit(2);
    }
    return args[at + 1];
  };
  const lang = valueOf("--lang");
  const rootArg = valueOf("--root");
  const root = rootArg ? resolve(rootArg) : resolve(dirname(fileURLToPath(import.meta.url)), "..");
  const result = check(join(root, "locales"), { lang });
  console.log(report(result));
  process.exit(result.errors.length ? 1 : 0);
};

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) main();
