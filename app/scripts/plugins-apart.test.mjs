import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import {
  amiss,
  amissInside,
  astray,
  crossing,
  insidesIn,
  othersIn,
  outsideIn,
  packagesIn,
  pastApiIn,
  pluginOf,
} from "./plugins-apart.mjs";

test("a relative import of the core counts one", () => {
  assert.equal(pastApiIn(`import { invoke } from "../core";`), 1);
  assert.equal(pastApiIn(`import { x } from "./core";`), 1);
  assert.equal(pastApiIn(`import { x } from "../../core";`), 1);
});

test("an import of the Tauri API counts one", () => {
  assert.equal(pastApiIn(`import { invoke } from "@tauri-apps/api/core";`), 1);
  assert.equal(pastApiIn(`import { open } from "@tauri-apps/plugin-dialog";`), 1);
});

test("an import of the api layer or of a library counts zero", () => {
  assert.equal(pastApiIn(`import { list } from "../api/tasks";`), 0);
  assert.equal(pastApiIn(`import { useState } from "react";`), 0);
  assert.equal(pastApiIn(`export const x = 1;`), 0);
});

test("a dynamic import of the core counts one", () => {
  assert.equal(pastApiIn(`const core = await import("../core");`), 1);
  assert.equal(pastApiIn(`const core = await import('@tauri-apps/api/core');`), 1);
});

test("several imports add up", () => {
  assert.equal(
    pastApiIn(`import { a } from "../core";\nimport { b } from "@tauri-apps/api/event";\nimport c from "react";`),
    2,
  );
});

test("a file name that only starts with core counts zero", () => {
  assert.equal(pastApiIn(`import { x } from "../coreish";`), 0);
});

test("the files of Brainsty belong to it", () => {
  assert.equal(pluginOf("brainsty.ts"), "brainsty");
  assert.equal(pluginOf("ui/brainsty/looks.ts"), "brainsty");
  assert.equal(pluginOf("ui/BrainstyView.tsx"), "brainsty");
  assert.equal(pluginOf("ui/SideBrainsty.tsx"), "brainsty");
  assert.equal(pluginOf("ui/brainstyLoaded.ts"), "brainsty");
});

test("the files of Agents belong to it", () => {
  assert.equal(pluginOf("ui/AgentCard.tsx"), "agents");
  assert.equal(pluginOf("ui/Agents.tsx"), "agents");
  assert.equal(pluginOf("skillMeter.ts"), "agents");
  assert.equal(pluginOf("ui/UserHooks.tsx"), "agents");
});

test("the AGENTS folder, connecting an agent and Tisty's own skills stay in the core", () => {
  assert.equal(pluginOf("agentsSync.ts"), undefined);
  assert.equal(pluginOf("ui/AgentWord.tsx"), undefined);
  assert.equal(pluginOf("knownAgents.ts"), undefined);
  assert.equal(pluginOf("agentsWelcome.ts"), undefined);
  assert.equal(pluginOf("ui/WelcomeAgents.tsx"), undefined);
  assert.equal(pluginOf("ui/TistySkills.tsx"), undefined);
});

test("the pieces Tisty draws the rows of a plugin with stay in the core", () => {
  assert.equal(pluginOf("agentGroups.ts"), undefined);
  assert.equal(pluginOf("ui/agentRows.ts"), undefined);
  assert.equal(pluginOf("ui/AgentGroupRows.tsx"), undefined);
  assert.equal(pluginOf("ui/HomeSkills.tsx"), undefined);
});

test("a file of the core belongs to no plugin", () => {
  assert.equal(pluginOf("App.tsx"), undefined);
  assert.equal(pluginOf("ui/Stage.tsx"), undefined);
  assert.equal(pluginOf("api/tasks.ts"), undefined);
});

const at = fileURLToPath(new URL("../src/ui/Docs.tsx", import.meta.url));
const known = new Set(["ui/BrainstyView.tsx", "ui/SideBrainsty.tsx", "ui/brainsty/looks.ts", "ui/Stage.tsx"]);
const exists = (path) => known.has(path);

test("an import of an entry point counts zero", () => {
  assert.equal(insidesIn(`import BrainstyView from "./BrainstyView";`, at, exists), 0);
  assert.equal(insidesIn(`import SideBrainsty from "./SideBrainsty";`, at, exists), 0);
});

test("an import of the insides of a plugin counts one", () => {
  assert.equal(insidesIn(`import { AGENTS_HUE } from "./brainsty/looks";`, at, exists), 1);
});

test("an import of the core or of a library counts zero", () => {
  assert.equal(insidesIn(`import Stage from "./Stage";`, at, exists), 0);
  assert.equal(insidesIn(`import { useState } from "react";`, at, exists), 0);
});

test("an import of a file that does not exist counts zero", () => {
  assert.equal(insidesIn(`import x from "./brainsty/gone";`, at, exists), 0);
});

test("an entry point and the insides add up to the insides only", () => {
  assert.equal(
    insidesIn(
      `import BrainstyView from "./BrainstyView";\nimport { AGENTS_HUE } from "./brainsty/looks";`,
      at,
      exists,
    ),
    1,
  );
});

for (const [name, check, said] of [
  ["amiss", amiss, /^new\.ts \(undefined\) reaches the core 1 times past app\/src\/api\/ \(allowed 0\)$/],
  ["amissInside", amissInside, /^new\.ts reaches into an official plugin 1 times past its entry points \(allowed 0\)$/],
]) {
  test(`${name}: equal counts are fine`, () => {
    assert.deepEqual(check({ "a.ts": 2 }, { "a.ts": 2 }), []);
    assert.deepEqual(check({}, {}), []);
  });

  test(`${name}: a count that goes up is reported`, () => {
    assert.equal(check({ "a.ts": 3 }, { "a.ts": 2 }).length, 1);
    const wrong = check({ "new.ts": 1 }, {});
    assert.equal(wrong.length, 1);
    assert.match(wrong[0], said);
  });

  test(`${name}: a count that goes down asks to lower it`, () => {
    const wrong = check({ "a.ts": 1 }, { "a.ts": 2 });
    assert.equal(wrong.length, 1);
    assert.match(wrong[0], /lower its count from 2$/);
  });

  test(`${name}: a file gone while still allowed asks to lower it to zero`, () => {
    const wrong = check({}, { "gone.ts": 2 });
    assert.equal(wrong.length, 1);
    assert.match(wrong[0], /^gone\.ts now .* 0 times: lower its count from 2$/);
  });
}

test("a plugin of core-plugins/ may climb within its own folder, never out of it", () => {
  const own = join("core-plugins", "notes");
  const at = join(own, "src", "ui", "list.ts");
  assert.deepEqual(outsideIn(`import { a } from "./row";\nimport { b } from "../../words";`, at, own), []);
  assert.deepEqual(outsideIn(`import { a } from "../../../features";`, at, own), ["../../../features"]);
  assert.deepEqual(outsideIn(`import { a } from "../../../other/src/x";`, at, own), ["../../../other/src/x"]);
});

test("every plugin of core-plugins/ is looked through for a path out of its folder", () => {
  const root = mkdtempSync(join(tmpdir(), "plugins-"));
  try {
    mkdirSync(join(root, "notes", "src"), { recursive: true });
    writeFileSync(join(root, "notes", "src", "a.ts"), `import { b } from "./b";\nimport { c } from "../../shared/c";\n`);
    assert.deepEqual(astray(root), ["notes/src/a.ts reaches ../../shared/c, outside its own folder"]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("core-plugins/biome.json lets a plugin take tisty-api and its own files, and nothing else of Tisty", () => {
  const probe = fileURLToPath(new URL(`../../core-plugins/_probe-${process.pid}/`, import.meta.url));
  const biome = createRequire(import.meta.url).resolve("@biomejs/biome/bin/biome");
  try {
    mkdirSync(join(probe, "src"), { recursive: true });
    const lines = [
      `import { a } from "react";`,
      `import { b } from "../../../app/src/core";`,
      `import { c } from "@tauri-apps/api/core";`,
      `import { d } from "../../../crates/tisty-core/src/lib";`,
      `import { e } from "tisty-editor/read";`,
      `import type { Filed } from "tisty-api";`,
      `import { f } from "./f";`,
      `export const all: unknown[] = [a, b, c, d, e, f, null as Filed | null];`,
    ];
    writeFileSync(join(probe, "src", "a.ts"), `${lines.join("\n")}\n`);
    const ran = spawnSync(process.execPath, [biome, "lint", "--vcs-use-ignore-file=false", "--max-diagnostics=50", probe], {
      cwd: fileURLToPath(new URL("../../core-plugins/", import.meta.url)),
      encoding: "utf8",
    });
    const said = `${ran.stdout}${ran.stderr}`;
    const refused = [...said.matchAll(/a\.ts:(\d+):\d+ lint\/style\/noRestrictedImports/g)].map(([, line]) => Number(line));
    assert.deepEqual(refused.sort((x, y) => x - y), [1, 2, 3, 4, 5], said);
  } finally {
    rmSync(probe, { recursive: true, force: true });
  }
});

test("the files of Diagrams, Ideas and the Diary belong to each", () => {
  for (const path of ["diagrams.ts", "drawing.ts", "ui/drawing/Diagramming.tsx", "ui/DiagramFinder.tsx", "ui/DiagramMaking.tsx"])
    assert.equal(pluginOf(path), "diagrams", path);
  for (const path of ["brainstorm.ts", "notes.ts", "ui/Notes.tsx", "ui/FileIdea.tsx", "ui/IdeaMark.tsx"])
    assert.equal(pluginOf(path), "ideas", path);
  for (const path of ["diary.ts", "ui/DiaryComposer.tsx", "ui/DiaryHead.tsx", "ui/DiaryView.tsx", "ui/diaryLoaded.ts", "ui/diaryPaging.ts"])
    assert.equal(pluginOf(path), "diary", path);
  for (const path of ["refusal.ts", "making.ts", "today.ts", "ui/DayCounts.tsx", "ui/RowNotes.tsx", "ui/Picking.tsx"])
    assert.equal(pluginOf(path), undefined, path);
});

test("only Diagrams names its own package, however it is imported", () => {
  for (const code of [
    `import { fenced } from "tisty-diagrams/read";`,
    `const studio = await import("tisty-diagrams/studio");`,
    `type Studio = typeof import("tisty-diagrams");`,
    `export { modKey } from "tisty-diagrams/macKeys";`,
  ]) {
    assert.equal(packagesIn(code, "refusal.ts"), 1, code);
    assert.equal(packagesIn(code, "ui/Notes.tsx"), 1, code);
    assert.equal(packagesIn(code, "ui/drawing/Diagramming.tsx"), 0, code);
    assert.equal(packagesIn(code, "diagrams.ts"), 0, code);
  }
  assert.equal(packagesIn(`import { x } from "tisty-diagrams-more";`, "refusal.ts"), 0);
});

test("an official plugin that takes another is named, its entry points included", () => {
  const notes = fileURLToPath(new URL("../src/ui/Notes.tsx", import.meta.url));
  const all = new Set(["diary.ts", "notes.ts", "api/documents.ts", "ui/SideBrainsty.tsx"]);
  const others = (code) => othersIn(code, notes, (path) => all.has(path));
  assert.deepEqual(others(`import { diaryFileIdea } from "../diary";`), ["diary.ts"]);
  assert.deepEqual(others(`import SideBrainsty from "./SideBrainsty";`), ["ui/SideBrainsty.tsx"]);
  assert.deepEqual(others(`import { ordered } from "../notes";\nimport { jot } from "../api/documents";`), []);
});

test("today no official plugin takes another, and no one else names the package of one", () => {
  assert.deepEqual(crossing(), []);
});

test("app/biome.json refuses the package of Diagrams past its files, and an official plugin that takes another", () => {
  const room = mkdtempSync(join(tmpdir(), "window-"));
  const biome = createRequire(import.meta.url).resolve("@biomejs/biome/bin/biome");
  const refusedIn = (path, lines) => {
    const at = join(room, "src", path);
    mkdirSync(dirname(at), { recursive: true });
    writeFileSync(at, `${lines.join("\n")}\n`);
    const ran = spawnSync(process.execPath, [biome, "lint", "--vcs-enabled=false", "--max-diagnostics=50", at], {
      cwd: room,
      encoding: "utf8",
    });
    const said = `${ran.stdout}${ran.stderr}`;
    assert.match(said, /Checked 1 file/, said);
    return [...said.matchAll(/:(\d+):\d+ lint\/style\/noRestrictedImports/g)].map(([, line]) => Number(line)).sort();
  };
  const lines = [
    `import { fenced } from "tisty-diagrams/read";`,
    `import { diaryFileIdea } from "../diary";`,
    `import { IDEA_AT_MOST } from "../notes";`,
    `import { viewDiagram } from "../drawing";`,
    `import { jot } from "../api/documents";`,
    `export const all: unknown[] = [fenced, diaryFileIdea, IDEA_AT_MOST, viewDiagram, jot];`,
  ];
  try {
    copyFileSync(fileURLToPath(new URL("../biome.json", import.meta.url)), join(room, "biome.json"));
    assert.deepEqual(refusedIn("ui/Sheet.tsx", lines), [1]);
    assert.deepEqual(refusedIn("ui/Notes.tsx", lines), [1, 2, 4]);
    assert.deepEqual(refusedIn("ui/DiaryView.tsx", lines), [1, 3, 4]);
    assert.deepEqual(refusedIn("ui/DiagramFinder.tsx", lines), [2, 3]);
    assert.deepEqual(refusedIn("diagrams.ts", [lines[0]]), []);
  } finally {
    rmSync(room, { recursive: true, force: true });
  }
});
