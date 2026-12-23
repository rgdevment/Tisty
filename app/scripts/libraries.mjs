// Writes the sha256 of every file of the libraries the installer shares with the plugins, as the lockfile has them now.
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { builtInto, TABLES } from "./sharedLibraries.ts";

const into = mkdtempSync(join(tmpdir(), "libraries-"));
try {
  await builtInto(into, true);
  console.log(`ok the tables in ${TABLES} say what is built now`);
} finally {
  rmSync(into, { recursive: true, force: true });
}
