import assert from "node:assert/strict";
import test from "node:test";
import { installEditionFixture } from "./fixture.mjs";

function start(license) {
  const target = {};
  const { effects } = installEditionFixture({ license }, target);
  return { effects, invoke: target.__TAURI__.core.invoke };
}

for (const license of ["missing", "invalid", "expired", "free"]) {
  test(`direct requests with ${license} license cannot claim an edition`, async () => {
    const { invoke, effects } = start(license);
    const forged = { edition: "Professional", features: { performance_sample: true, dns_repair: true, optimization_snapshot: true } };
    assert.equal((await invoke("account", { request: { action: "state" } })).edition, "Free");
    await assert.rejects(invoke("performance_sample", forged), /fixture-edition-denied/);
    await assert.rejects(invoke("optimization_snapshot", forged), /fixture-edition-denied/);
    await assert.rejects(invoke("dns_repair", { ...forged, confirmed: true }), /fixture-edition-denied/);
    assert.deepEqual(effects, { samples: 0, repairs: 0, snapshots: 0 });
  });
}

for (const license of ["plus", "Standard", "Advanced", "Professional", "Business Standard", "Business Premium", "Enterprise"]) {
  test(`${license} mock sample and opt-in simulated repair`, async () => {
    const { invoke, effects } = start(license);
    const sample = await invoke("performance_sample");
    assert.deepEqual(sample.cpu_cores, [{ group: 0, index: 0, percent: 20 }]);
    assert.equal(sample.gpu_percent, null);
    const snapshot = await invoke("optimization_snapshot");
    assert.deepEqual(snapshot.top, [{ name: "fixture.exe", working_set_bytes: 4096 }]);
    for (const confirmed of [undefined, false, "true", 1, null]) {
      await assert.rejects(invoke("dns_repair", { confirmed }), /fixture-consent-required/);
    }
    assert.deepEqual(effects, { samples: 1, repairs: 0, snapshots: 1 });
    assert.equal((await invoke("dns_repair", { confirmed: true })).state, "simulated");
    assert.deepEqual(effects, { samples: 1, repairs: 1, snapshots: 1 });
  });
}

test("the legacy label maps to Standard and preserves its rights", async () => {
  const { invoke } = start("plus");
  const plus = await invoke("account", { request: { action: "state" } });
  const professional = await start("professional").invoke("account", { request: { action: "state" } });
  assert.equal(plus.plan, "Standard");
  assert.equal(plus.edition, "Standard");
  assert(!plus.features.includes("diagnostics.advanced"));
  assert(professional.features.includes("diagnostics.advanced"));
});

test("a foreground monitoring trial in the fixture grants exactly that scope", async () => {
  const { invoke } = start("Free");
  const active = await invoke("trial", {request:{action:"start",feature:"monitoring.session"}});
  assert.equal(active.status,"active");
  await invoke("performance_sample",{scope:"monitoring"});
  await assert.rejects(invoke("performance_sample",{scope:"gaming"}));
  await assert.rejects(invoke("optimization_snapshot"));
  await assert.rejects(invoke("trial",{request:{action:"start",feature:"optimization.snapshot"}}));
  assert.equal((await invoke("account",{request:{action:"state"}})).edition,"Free");
});
