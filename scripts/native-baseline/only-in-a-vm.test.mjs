import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const here = fileURLToPath(new URL(".", import.meta.url));
const guard = join(here, "only-in-a-vm.ps1");
const shell = ["pwsh", "powershell"].find((one) => spawnSync(one, ["-NoProfile", "-Command", "exit 0"]).status === 0);
const quoted = (said) => `'${said.replaceAll("'", "''")}'`;

// Only the check is ever loaded here: the scripts it guards are read as text and never run.
const asked = (command) => {
  const run = spawnSync(shell, ["-NoProfile", "-Command", `. ${quoted(guard)}; ${command}`], { encoding: "utf8" });
  return { status: run.status, said: `${run.stdout}${run.stderr}`.trim() };
};
const refusal = (maker, model, from) => asked(`Get-BaselineRefusal ${quoted(maker)} ${quoted(model)} ${quoted(from)}`).said;

test("only a virtual machine and only the baseline's folder will do", { skip: !shell }, () => {
  const folder = "C:\\baseline\\in";
  assert.equal(refusal("Microsoft Corporation", "Virtual Machine", folder), "");
  assert.equal(refusal("VMware, Inc.", "VMware20,1", `${folder}\\`), "");
  for (const [maker, model] of [
    ["Microsoft Corporation", "Surface Laptop 7"],
    ["ASUS", "System Product Name"],
    ["", ""],
  ])
    assert.match(refusal(maker, model, folder), /not a virtual machine/, model);
  assert.match(refusal("Microsoft Corporation", "Virtual Machine", "C:\\Users\\me\\Tisty\\scripts\\native-baseline"), /only run from/);
  assert.match(refusal("Microsoft Corporation", "Virtual Machine", ""), /only run from/);
});

test("a .tisty nobody marked is never replaced", { skip: !shell }, () => {
  // The message itself: the console wraps an error at its own width, in the middle of a sentence.
  const kept = (store) => asked(`try { Assert-BaselineStore ${quoted(store)}; 'went on' } catch { $_.Exception.Message }`).said;
  assert.match(kept(here), /was not made by these scripts/);
  assert.doesNotMatch(kept(here), /went on/);
  assert.equal(kept(join(tmpdir(), "no-such-tisty")), "went on");
});

test("every script asks before it does anything", () => {
  const first = (name) =>
    readFileSync(join(here, name), "utf8")
      .replace(/^(?:#.*\n)*/, "")
      .replace(/^param\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)\n/, "")
      .split("\n");
  const scripts = readdirSync(here).filter((name) => name.endsWith(".ps1") && name !== "only-in-a-vm.ps1");
  assert.ok(scripts.length >= 6);
  for (const name of scripts) {
    const [stop, load, check] = first(name);
    assert.equal(stop, "$ErrorActionPreference = 'Stop'", name);
    if (load === '. "$PSScriptRoot\\guest.ps1"') continue;
    assert.equal(load, '. "$PSScriptRoot\\only-in-a-vm.ps1"', name);
    assert.equal(check, "Assert-BaselineMachine $PSScriptRoot", name);
  }
});
