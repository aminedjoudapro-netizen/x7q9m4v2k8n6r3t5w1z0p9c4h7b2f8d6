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
  assert(["Free", "Plus", "Professional"].includes(scenario), "Set SYSTEMWORKS_TEST_EDITION to the expected edition");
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
      try {
        const args = expected === "Free" ? { edition: "Professional", features: ["performance_sample"] } : {};
        return { state, result: { sample: await invoke("performance_sample", args) } };
      } catch (error) {
        return { state, result: { denied: String(error) } };
      }
    }, scenario);

    assert.equal(state.edition, scenario);
    assert(Array.isArray(state.features));
    if (scenario === "Free") {
      assert.deepEqual(state.features, []);
      assert.equal(result.denied, "edition_required");
    } else {
      assert(state.features.includes("performance_sample"));
      assert(state.features.includes("dns_repair"));
      assert.equal(state.features.includes("advanced_correlation"), scenario === "Professional");
      const sample = result.sample;
      assert(sample, result.denied ?? "Missing native sample");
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
