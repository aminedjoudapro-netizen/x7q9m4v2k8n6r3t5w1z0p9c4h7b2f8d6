import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import test from "node:test";

const project = new URL("../../", import.meta.url);
const paths = ["src/entitlements.rs", "commercial/editions.json"];
const historical = paths.every(path => !existsSync(new URL(path, project)));

const read = path => readFile(new URL(path, project), "utf8");
const rust = async path => (await read(path)).replace(/\/\/[^\n]*|\/\*[\s\S]*?\*\//g, " ");

test("published native edition catalogue", { skip: historical && process.env.SYSTEMWORKS_REQUIRE_EDITION_CONTRACT !== "1" },
  async () => {
    const editions = JSON.parse(await read("commercial/editions.json"));
    assert.deepEqual(Object.keys(editions).sort(), ["Free", "Plus", "Professional"]);
    assert.deepEqual(editions.Free, []);
    assert.deepEqual([...editions.Plus].sort(), ["dns_repair", "optimization_snapshot", "performance_sample"]);
    assert.deepEqual([...editions.Professional].sort(), ["advanced_correlation", "dns_repair", "optimization_snapshot", "performance_sample"]);
  }
);

function body(main, command) {
  const sections = main.split("#[tauri::command]");
  const source = sections.find(section => new RegExp(`^\\s*async\\s+fn\\s+${command}\\s*\\(`).test(section));
  assert(source, `Missing native handler: ${command}`);
  return source;
}

function appearsInOrder(source, patterns) {
  let position = 0;
  for (const pattern of patterns) {
    const match = pattern.exec(source.slice(position));
    assert(match, `Missing or out-of-order native statement matching ${pattern}`);
    position += match.index + match[0].length;
  }
}

test("native handlers authorize the local signed edition before dispatch", {
  skip: historical && process.env.SYSTEMWORKS_REQUIRE_EDITION_CONTRACT !== "1"
}, async () => {
  const main = await rust("src/main.rs");
  const entitlements = await rust("src/entitlements.rs");
  appearsInOrder(entitlements, [
    /fn\s+require\s*\(/,
    /licensing::status\(dir\)\s*\?/,
    /features\(&state\["plan"\]\)/,
    /edition_required/
  ]);
  appearsInOrder(body(main, "performance_sample"), [
    /device_store\(&app\)\s*\?/,
    /entitlements::require\(&dir,\s*"performance_sample"\)\s*\?/,
    /performance_sample::sample\(\)/
  ]);
  appearsInOrder(body(main, "optimization_snapshot"), [
    /device_store\(&app\)\s*\?/,
    /entitlements::require\(&dir,\s*"optimization_snapshot"\)\s*\?/,
    /process_pressure::snapshot\(\)/
  ]);
  appearsInOrder(body(main, "dns_repair"), [
    /if\s+!confirmed\s*\{\s*return\s+Err\("dns_confirmation_required"/,
    /device_store\(&app\)\s*\?/,
    /entitlements::require\(&dir,\s*"dns_repair"\)\s*\?/,
    /dns_repair::repair\(confirmed\)/
  ]);
});
