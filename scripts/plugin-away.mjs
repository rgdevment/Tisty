import { exec, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";

// What someone with no clone of Tisty does: starts a plugin as npm create does it, and checks it there.
// Given the folder of the Diary's repository, it does the same with a plugin started from it: node scripts/plugin-away.mjs [--diary <folder>]
const KIT = fileURLToPath(new URL("plugin-kit.mjs", import.meta.url));

// Windows may hand a folder over by its short name, like RUNNER~1, and a tool that asks the disk gets the long one: the template has to build from both.
function short(path) {
  if (process.platform !== "win32") return path;
  const line = `for %I in ("${path}") do @echo %~sI`;
  const said = spawnSync("cmd", ["/d", "/c", line], { encoding: "utf8", windowsVerbatimArguments: true }).stdout.trim();
  return existsSync(said) ? said : path;
}

const at = process.argv.indexOf("--diary");
if (at > 0 && !process.argv[at + 1]) throw new Error("name the folder of the repository of the Diary after --diary");
const diary = at > 0 ? resolve(process.argv[at + 1]) : undefined;
const room = mkdtempSync(join(tmpdir(), "a plugin of mine "));
const creator = join(room, "creator");
mkdirSync(join(room, "of mine"));
const mine = short(join(room, "of mine"));

function run(what, cwd) {
  const said = spawnSync(what, { cwd, encoding: "utf8", shell: true });
  if (said.status !== 0) console.error(`x  ${what}\n${said.stdout}${said.stderr}`);
  return said;
}

run(`"${process.execPath}" "${KIT}" --create "${creator}"${diary ? ` --diary "${diary}"` : ""}`, room);
run("npm pack --silent", creator);
const packed = join(creator, readdirSync(creator).find((name) => name.endsWith(".tgz")) ?? "nothing.tgz");
const STARTS = { "first-plugin": "", ...(diary && { "my-diary": " --from diary" }) };
for (const [id, from] of Object.entries(STARTS)) run(`npm exec --yes --package="${packed}" -- create-tisty-plugin ${id} --author Ana --github ana${from}`, mine);

async function checks(id) {
  const own = join(mine, id);
  if (!existsSync(own)) return [`${id}: npm create made no plugin`];
  const { code = 0, stdout, stderr } = await promisify(exec)("npm run check", { cwd: own, maxBuffer: 1 << 26 }).catch((why) => why);
  console.log(`${stdout}${stderr}`);
  return code === 0 && stdout.includes("Not checked, and Tisty may still refuse it") ? [] : [`${id} does not check out of Tisty's repository`];
}
const wrong = (await Promise.all(Object.keys(STARTS).map(checks))).flat();
rmSync(room, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
if (wrong.length > 0) {
  for (const one of wrong) console.error(`x  ${one}`);
  process.exit(1);
}
console.log(`ok a plugin just created, from the template${diary ? " or from the Diary" : ""}, installs, builds and checks in a folder of its own, and says what it could not check`);
