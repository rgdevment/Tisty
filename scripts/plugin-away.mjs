import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

// What someone with no clone of Tisty does: starts a plugin as npm create does it, and checks it there.
const KIT = fileURLToPath(new URL("plugin-kit.mjs", import.meta.url));

// Windows may hand a folder over by its short name, like RUNNER~1, and a tool that asks the disk gets the long one: the template has to build from both.
function short(path) {
  if (process.platform !== "win32") return path;
  const line = `for %I in ("${path}") do @echo %~sI`;
  const said = spawnSync("cmd", ["/d", "/c", line], { encoding: "utf8", windowsVerbatimArguments: true }).stdout.trim();
  return existsSync(said) ? said : path;
}

const room = mkdtempSync(join(tmpdir(), "a plugin of mine "));
const creator = join(room, "creator");
mkdirSync(join(room, "of mine"));
const mine = short(join(room, "of mine"));

function run(what, cwd) {
  const said = spawnSync(what, { cwd, encoding: "utf8", shell: true });
  if (said.status !== 0) console.error(`x  ${what}\n${said.stdout}${said.stderr}`);
  return said;
}

run(`"${process.execPath}" "${KIT}" --create "${creator}"`, room);
run("npm pack --silent", creator);
const packed = join(creator, readdirSync(creator).find((name) => name.endsWith(".tgz")) ?? "nothing.tgz");
run(`npm exec --yes --package="${packed}" -- create-tisty-plugin first-plugin --author Ana --github ana`, mine);
const own = join(mine, "first-plugin");
const said = existsSync(own) ? run("npm run check", own) : { status: 1, stdout: "", stderr: "npm create made no plugin" };
console.log(`${said.stdout}${said.stderr}`);
rmSync(room, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
if (said.status !== 0 || !said.stdout.includes("Not checked, and Tisty may still refuse it")) {
  console.error("x  a plugin just created does not check out of Tisty's repository");
  process.exit(1);
}
console.log("ok a plugin just created installs, builds and checks in a folder of its own, and says what it could not check");
