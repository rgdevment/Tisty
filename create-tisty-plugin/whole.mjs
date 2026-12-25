import { existsSync } from "node:fs";
import { join } from "node:path";

// Packed without the Diary it works all the same, so npm would publish it with nothing said.
const lacking = ["template", "diary"].filter(
  (one) => !existsSync(join(import.meta.dirname, one, "manifest.json")),
);
for (const one of lacking)
  console.error(
    `x  ${one}/ is not in this package, and nobody gets it published without: write the package again with scripts/plugin-kit.mjs --create <folder> --diary <the folder of the Diary's repository>`,
  );
if (lacking.length > 0) process.exitCode = 1;
