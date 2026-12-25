import { exec, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";

// What someone with no clone of Tisty does: starts a plugin as npm create does it, and checks it there.
const CREATOR = fileURLToPath(new URL("../npm/create-plugin", import.meta.url));

// Windows may hand a folder over by its short name, like RUNNER~1, and a tool that asks the disk gets the long one: the template has to build from both.
function short(path) {
  if (process.platform !== "win32") return path;
  const line = `for %I in ("${path}") do @echo %~sI`;
  const said = spawnSync("cmd", ["/d", "/c", line], { encoding: "utf8", windowsVerbatimArguments: true }).stdout.trim();
  return existsSync(said) ? said : path;
}

const room = mkdtempSync(join(tmpdir(), "a plugin of mine "));
mkdirSync(join(room, "of mine"));
const mine = short(join(room, "of mine"));

function run(what, cwd) {
  const said = spawnSync(what, { cwd, encoding: "utf8", shell: true });
  if (said.status !== 0) console.error(`x  ${what}\n${said.stdout}${said.stderr}`);
  return said;
}

run(`npm pack --silent --pack-destination "${room}"`, CREATOR);
const packed = join(room, readdirSync(room).find((name) => name.endsWith(".tgz")) ?? "nothing.tgz");
run(`npm exec --yes --package="${packed}" -- create-tisty-plugin first-plugin --author Ana --github ana`, mine);

async function checks(id) {
  const own = join(mine, id);
  if (!existsSync(own)) return [`${id}: npm create made no plugin`];
  if (!existsSync(join(own, ".gitignore"))) return [`${id} came without its .gitignore`];
  const { code = 0, stdout, stderr } = await promisify(exec)("npm run check", { cwd: own, maxBuffer: 1 << 26 }).catch((why) => why);
  console.log(`${stdout}${stderr}`);
  return code === 0 && stdout.includes("Not checked, and Tisty may still refuse it") ? [] : [`${id} does not check out of Tisty's repository`];
}
const wrong = await checks("first-plugin");
rmSync(room, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
if (wrong.length > 0) {
  for (const one of wrong) console.error(`x  ${one}`);
  process.exit(1);
}
console.log(`ok a plugin just created, from the template, installs, builds and checks in a folder of its own, and says what it could not check`);
