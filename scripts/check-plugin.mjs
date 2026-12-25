import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { judgedBy, OFFICIAL, told } from "../create-tisty-plugin/template/sdk/check.mjs";

const ROOT = fileURLToPath(new URL("..", import.meta.url));

// Tisty's own rules, from the crate the app installs a plugin with: inside Tisty nothing is left unchecked.
const args = process.argv.slice(2);
const official = args.includes(OFFICIAL);
const [folder] = args.filter((one) => one !== OFFICIAL);
if (!folder || !existsSync(folder)) {
  console.error("name the plugin's folder: node scripts/check-plugin.mjs <folder> [--official]");
  process.exit(2);
}
const judge = judgedBy("cargo", ["run", "-q", "-p", "tisty-check-plugin", "--", ...(official ? [OFFICIAL] : [])], ROOT);
await told(folder, { judge, official });
