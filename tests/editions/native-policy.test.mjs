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
    const names = ["Free", "Standard", "Advanced", "Professional", "Business Standard", "Business Premium", "Enterprise"];
    assert.deepEqual(Object.keys(editions), names);
    const expected = ["diagnostics.basic", "repairs.guided"];
    for (const name of names) {
      if (name === "Standard") expected.push("repairs.services", "repairs.dns", "optimization.snapshot", "monitoring.session", "gaming.session");
      if (name === "Advanced") expected.push("monitoring.background", "diagnostics.deep", "optimization.cleanup");
      if (name === "Professional") expected.push("diagnostics.advanced");
      assert.deepEqual([...editions[name]].sort(), [...expected].sort(), name);
    }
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
    /effective_features\(&state\)\.contains\(&feature\)/,
    /edition_required/
  ]);
  appearsInOrder(body(main, "performance_sample"), [
    /device_store\(&app\)\s*\?/,
    /entitlements::require\(&dir,\s*(?:feature|"performance_sample"|"monitoring.session")\)\s*\?/,
    /performance_sample::sample\(\)/
  ]);
  appearsInOrder(body(main, "optimization_snapshot"), [
    /device_store\(&app\)\s*\?/,
    /entitlements::require\(&dir,\s*"optimization(?:_|\.)snapshot"\)\s*\?/,
    /process_pressure::snapshot\(\)/
  ]);
  appearsInOrder(body(main, "service_repair"), [
    /entitlements::require\(&dir,\s*"repairs\.services"\)\s*\?/,
    /service_repair::execute\(&service,\s*exit,\s*confirmed\)/
  ]);
  appearsInOrder(body(main, "cleanup_staging"), [
    /entitlements::require\(&device,\s*"optimization\.cleanup"\)\s*\?/,
    /with_store\(&storage,\s*\|store\|\s*\{/,
    /if\s+confirmed\s*!=\s*Some\(true\)/, /store\.intervene\("staging_cleanup"/, /store\.cleanup\(file\.as_deref\(\)/
  ]);
  appearsInOrder(body(main, "dns_repair"), [
    /if\s+!confirmed\s*\{\s*return\s+Err\("dns_confirmation_required"/,
    /device_store\(&app\)\s*\?/,
    /entitlements::require\(&dir,\s*"(?:dns_repair|repairs\.dns)"\)\s*\?/,
    /dns_repair::repair\(confirmed\)/
  ]);
});
