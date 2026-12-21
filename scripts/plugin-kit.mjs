import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = fileURLToPath(new URL("..", import.meta.url));
const API = join(ROOT, "packages", "tisty-api");
const KIT = join(ROOT, "templates", "plugin", "tisty");
const IMPORT = /^import type [^;]*? from "\.\/[A-Za-z]+";\n/gm;

/** The types of the API as one file, so a plugin's author needs no package of Tisty's. */
export function typesIn(files, license) {
  const code = Object.keys(files)
    .filter((name) => name !== "index.ts")
    .sort()
    .map((name) => files[name].replaceAll("\r\n", "\n").replace(IMPORT, "").trim());
  const taken = code.find((one) => /^\s*(?:import|export [^;{]*\sfrom)\s/m.test(one));
  if (taken) throw new Error(`the API takes something of its own that this does not carry:\n${taken.slice(0, 200)}`);
  return `// What a plugin may know of Tisty, types alone. Written by scripts/plugin-kit.mjs from packages/tisty-api: do not edit.
// SPDX-License-Identifier: ${license}

${code.join("\n\n")}
`;
}

function made() {
  const src = join(API, "src");
  const files = Object.fromEntries(readdirSync(src).map((name) => [name, readFileSync(join(src, name), "utf8")]));
  const { license } = JSON.parse(readFileSync(join(API, "package.json"), "utf8"));
  const told = spawnSync("cargo", ["run", "-q", "-p", "tisty-check-plugin", "--", "--rules"], {
    cwd: ROOT,
    encoding: "utf8",
    stdio: ["ignore", "pipe", "inherit"],
  });
  if (told.status !== 0) throw new Error("tisty-check-plugin did not tell its rules");
  return {
    "api.d.ts": typesIn(files, license),
    "rules.json": `${told.stdout.trim()}\n`,
    "seal.js": readFileSync(join(ROOT, "app/src-tauri/src/plugin_seal.js"), "utf8").replaceAll("\r\n", "\n"),
  };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const wanted = made();
  const behind = Object.entries(wanted).filter(([name, text]) => {
    const at = join(KIT, name);
    return !existsSync(at) || readFileSync(at, "utf8").replaceAll("\r\n", "\n") !== text;
  });
  if (!process.argv.includes("--check")) {
    for (const [name, text] of behind) writeFileSync(join(KIT, name), text);
    console.log(`ok templates/plugin/tisty is up to date${behind.map(([name]) => `, ${name} written anew`).join("")}`);
  } else if (behind.length > 0) {
    for (const [name] of behind) console.error(`x  templates/plugin/tisty/${name} is behind Tisty: run node scripts/plugin-kit.mjs`);
    process.exitCode = 1;
  } else {
    console.log("ok what the plugin template carries of Tisty is what Tisty is now");
  }
}
