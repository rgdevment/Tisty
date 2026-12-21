import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { fileURLToPath } from "node:url";

// What someone with no clone of Tisty does: takes the template to a folder of their own, and checks it there.
const FROM = fileURLToPath(new URL("../templates/plugin", import.meta.url));
const LEFT = new Set(["node_modules", "package"]);

// Windows may hand a folder over by its short name, like RUNNER~1, and a tool that asks the disk gets the long one: the template has to build from both.
function short(path) {
  if (process.platform !== "win32") return path;
  const line = `for %I in ("${path}") do @echo %~sI`;
  const said = spawnSync("cmd", ["/d", "/c", line], { encoding: "utf8", windowsVerbatimArguments: true }).stdout.trim();
  return existsSync(said) ? said : path;
}

const room = mkdtempSync(join(tmpdir(), "a plugin of mine "));
mkdirSync(join(room, "open tasks"));
const own = short(join(room, "open tasks"));
cpSync(FROM, own, { recursive: true, filter: (from) => !LEFT.has(basename(from)) });
const said = spawnSync("npm run check", { cwd: own, encoding: "utf8", shell: true });
console.log(`${said.stdout}${said.stderr}`);
rmSync(room, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
if (said.status !== 0 || !said.stdout.includes("Not checked, and Tisty may still refuse it")) {
  console.error("x  the template does not check out of Tisty's repository");
  process.exit(1);
}
console.log("ok the template installs, builds and checks in a folder of its own, and says what it could not check");
