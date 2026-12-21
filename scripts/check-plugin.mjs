import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { judgedBy, told } from "../templates/plugin/tisty/check.mjs";

const ROOT = fileURLToPath(new URL("..", import.meta.url));

// Tisty's own rules, from the crate the app installs a plugin with: inside Tisty nothing is left unchecked.
const [folder] = process.argv.slice(2);
if (!folder || !existsSync(folder)) {
  console.error("name the plugin's folder: node scripts/check-plugin.mjs <folder>");
  process.exit(2);
}
await told(folder, judgedBy("cargo", ["run", "-q", "-p", "tisty-check-plugin", "--"], ROOT));
