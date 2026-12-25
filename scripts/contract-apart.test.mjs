import assert from "node:assert/strict";
import { test } from "node:test";
import { carried } from "./contract-apart.mjs";

test("the schemas Tauri brings are not the ones that write the contract", () => {
  assert.deepEqual(carried("tauri-utils v2.11.0|build\nschemars v0.8.22|default,derive\ntisty-plugin v0.1.0 (/tisty/crates/tisty-plugin)|\n"), []);
});

test("the feature that brings the officials a build carries is found", () => {
  assert.equal(carried("tisty-plugin v0.1.0 (/tisty/crates/tisty-plugin)|officials\n").length, 1);
});

test("the library and the feature that write the contract are found", () => {
  assert.deepEqual(carried("schemars v1.2.3|default,derive,std\n"), ["schemars v1.2.3|default,derive,std"]);
  assert.equal(carried("tisty-plugin v0.1.0 (/tisty/crates/tisty-plugin)|contract\n").length, 1);
  assert.equal(carried("tisty-plugin v0.1.0 (/tisty/crates/tisty-plugin)|contract,default (*)\n").length, 1);
});
