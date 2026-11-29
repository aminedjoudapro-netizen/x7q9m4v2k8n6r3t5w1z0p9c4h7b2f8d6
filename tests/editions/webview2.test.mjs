import assert from "node:assert/strict";
import { createRequire } from "node:module";
import test from "node:test";

const endpoint = process.env.SYSTEMWORKS_TEST_CDP;
const scenario = process.env.SYSTEMWORKS_TEST_EDITION;
const require = createRequire(new URL("../ui/package.json", import.meta.url));

test("direct edition check on the Windows validation WebView2", {
  skip: process.platform !== "win32" || !endpoint,
  timeout: 30_000
}, async () => {
  const url = new URL(endpoint);
  assert.equal(url.protocol, "http:");
  assert.equal(url.hostname, "127.0.0.1");
  assert(url.port && !url.username && !url.password, "Expected an isolated loopback CDP endpoint");
  const names = ["Free", "Standard", "Advanced", "Professional", "Business Standard", "Business Premium", "Enterprise"];
  assert(names.includes(scenario), "Set SYSTEMWORKS_TEST_EDITION to the expected edition");
  const { chromium } = require("@playwright/test");
  const browser = await chromium.connectOverCDP(url.origin, { timeout: 5000 });
  try {
    const page = browser.contexts().flatMap(context => context.pages()).find(candidate =>
      /^(?:https?:\/\/tauri\.localhost|tauri:\/\/localhost)\//.test(candidate.url())
    );
    assert(page, "Open the isolated SystemWorks validation window before this test");
    const { state, result } = await page.evaluate(async expected => {
      const invoke = window.__TAURI__.core.invoke;
      const state = await invoke("account", { request: { action: "state" } });
      async function probe(command) {
        const args = expected === "Free" ? { edition: "Professional", features: [command] } : {};
        try {
          return { value: await invoke(command, args) };
        } catch (error) {
          return { denied: String(error) };
        }
      }
      const sample = await probe("performance_sample");
      const snapshot = await probe("optimization_snapshot");
      return { state, result: { sample, snapshot } };
    }, scenario);

    assert.equal(state.edition, scenario);
    assert(Array.isArray(state.features));
    if (scenario === "Free") {
      assert.deepEqual([...state.features].sort(), ["diagnostics.basic", "repairs.guided"]);
      assert.equal(result.sample.denied, "edition_required");
      assert.equal(result.snapshot.denied, "edition_required");
    } else {
      assert(state.features.includes("monitoring.session"));
      assert(state.features.includes("repairs.dns"));
      assert.equal(state.features.includes("diagnostics.advanced"), names.indexOf(scenario) >= 3);
      assert.equal(state.features.includes("monitoring.background"), names.indexOf(scenario) >= 2);
      assert(state.features.includes("optimization.snapshot"));
      const snapshot = result.snapshot.value;
      assert(snapshot, result.snapshot.denied ?? "Missing native process snapshot");
      assert(Number.isInteger(snapshot.readable) && snapshot.readable >= 0);
      assert(Number.isInteger(snapshot.unavailable) && snapshot.unavailable >= 0);
      assert(Array.isArray(snapshot.top));
      assert.equal(snapshot.top.length, Math.min(5, snapshot.readable));
      assert.equal(typeof snapshot.working_set_notice?.en, "string");
      assert.equal(typeof snapshot.working_set_notice?.fr, "string");
      if (snapshot.memory !== null) {
        const { total_bytes, available_bytes, used_bytes, load_percent } = snapshot.memory;
        assert(Number.isSafeInteger(total_bytes) && total_bytes > 0);
        assert(Number.isSafeInteger(available_bytes) && available_bytes >= 0);
        assert(Number.isSafeInteger(used_bytes) && used_bytes >= 0);
        assert.equal(available_bytes + used_bytes, total_bytes);
        assert(Number.isInteger(load_percent) && load_percent >= 0 && load_percent <= 100);
      }
      if (snapshot.memory?.load_percent >= 85) {
        assert.equal(snapshot.recommendation?.id, "resample_high_memory_usage");
        assert.equal(typeof snapshot.recommendation.en, "string");
        assert.equal(typeof snapshot.recommendation.fr, "string");
      } else {
        assert.equal(snapshot.recommendation, null);
      }
      let previous = Infinity;
      for (const process of snapshot.top) {
        assert(typeof process.name === "string" && process.name.length > 0);
        assert(Number.isSafeInteger(process.working_set_bytes) && process.working_set_bytes >= 0);
        assert(process.working_set_bytes <= previous);
        previous = process.working_set_bytes;
      }
      const sample = result.sample.value;
      assert(sample, result.sample.denied ?? "Missing native sample");
      if (sample.sample_window_ms === null) {
        assert.equal(sample.cpu_cores, null);
        assert.equal(sample.gpu_percent, null);
      } else {
        assert(Number.isInteger(sample.sample_window_ms) && sample.sample_window_ms > 0);
      }
      assert(sample.gpu_percent === null || (
        Number.isFinite(sample.gpu_percent) && sample.gpu_percent >= 0 && sample.gpu_percent <= 100
      ));
      assert(sample.cpu_cores === null || Array.isArray(sample.cpu_cores));
      for (const { group, index, percent } of sample.cpu_cores ?? []) {
        assert(Number.isInteger(group) && Number.isInteger(index) && Number.isFinite(percent));
        assert(percent >= 0 && percent <= 100);
      }
    }
  } finally {
    await browser.close();
  }
});
