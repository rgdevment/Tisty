import { copyFileSync, existsSync, mkdirSync, statSync, watch as watchFs, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { BCP47, REFERENCE, check, invalidCode, referenceFiles, report } from "./locales.mjs";

const isDir = (path) => existsSync(path) && statSync(path).isDirectory();

const parentOf = (localesDir, code) => {
  for (let at = code; at.includes("-"); ) {
    at = at.slice(0, at.lastIndexOf("-"));
    if (isDir(join(localesDir, at))) return at;
  }
  return null;
};

export const prepare = (root, code) => {
  const localesDir = join(root, "locales");
  const dir = join(localesDir, code);
  if (!isDir(join(localesDir, REFERENCE))) throw new Error(`there is no ${REFERENCE} folder in ${localesDir}. Run this from a clone of Tisty.`);
  if (isDir(dir)) return { created: false, dir, files: [], parent: null };
  if (existsSync(dir)) throw new Error(`locales/${code} exists, but it is a file, not a folder. Move it away and run this again.`);
  const files = referenceFiles(localesDir);
  const parent = parentOf(localesDir, code);
  for (const file of files) {
    const to = join(dir, file);
    mkdirSync(dirname(to), { recursive: true });
    if (parent) writeFileSync(to, "{}\n");
    else copyFileSync(join(localesDir, REFERENCE, file), to);
  }
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, "meta.json"), '{\n  "name": ""\n}\n');
  return { created: true, dir, files: ["meta.json", ...files], parent };
};

export const checkOnce = (root, code) => {
  try {
    const result = check(join(root, "locales"), { lang: code });
    return { errors: result.errors.length, text: report(result) };
  } catch (error) {
    return { errors: 1, text: `The check could not read the folder (${error.message}). Save the file again.` };
  }
};

export const watch = (root, code, onReport, { delay = 200, onStop = () => {} } = {}) => {
  const dir = join(root, "locales", code);
  let timer = null;
  const run = () => onReport(checkOnce(root, code));
  // One save fires several events, and a file can be half written on the first one.
  const watcher = watchFs(dir, { recursive: true }, () => {
    clearTimeout(timer);
    timer = setTimeout(run, delay);
  });
  const stop = () => {
    clearTimeout(timer);
    watcher.close();
  };
  watcher.on("error", (error) => {
    stop();
    onStop(error);
  });
  return stop;
};

const parseArgs = (args) => {
  const rootAt = args.indexOf("--root");
  if (rootAt !== -1 && (!args[rootAt + 1] || args[rootAt + 1].startsWith("--"))) return { usage: "--root needs a value, like: npm run translate -- fr --root some/folder" };
  const codes = args.filter((arg, at) => !arg.startsWith("--") && !(rootAt !== -1 && at === rootAt + 1));
  if (codes.length > 1) return { usage: `One language at a time: npm run translate -- ${codes[0]}` };
  const [code] = codes;
  if (!code) return { usage: "Say which language, by its code: npm run translate -- fr" };
  if (!BCP47.test(code)) return { usage: invalidCode(code) };
  const root = rootAt !== -1 ? resolve(args[rootAt + 1]) : resolve(dirname(fileURLToPath(import.meta.url)), "..");
  return { code, root, once: args.includes("--once") };
};

const main = () => {
  const { usage, code, root, once } = parseArgs(process.argv.slice(2));
  if (usage) {
    console.error(usage);
    process.exit(2);
  }

  let prepared;
  try {
    prepared = prepare(root, code);
  } catch (error) {
    console.error(`Nothing was created: ${error.message}`);
    process.exit(2);
  }
  const { created, dir, files, parent } = prepared;
  if (created) {
    console.log(`Created locales/${code}/ with ${files.length} files.`);
    console.log(
      parent
        ? `Each file is {} for now: what you leave out comes from locales/${parent}/. Add only the lines that differ.`
        : "The files hold the English texts: replace the text on the right of each line.",
    );
    console.log(`First, write the language's name in locales/${code}/meta.json, as its speakers write it.`);
  } else console.log(`locales/${code}/ already exists. Nothing was changed in it; only checking it.`);

  const show = ({ text }) => console.log(`\n[${new Date().toLocaleTimeString()}] locales/${code}\n${text}`);
  const first = checkOnce(root, code);
  show(first);
  if (once) process.exit(first.errors ? 1 : 0);
  watch(root, code, show, {
    onStop: (error) => {
      console.error(`Stopped watching locales/${code}/: ${error.message}`);
      process.exit(1);
    },
  });
  console.log(`\nWatching ${dir}. Every save is checked. Stop with Ctrl+C. When you are done, open the pull request as usual.`);
};

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) main();
