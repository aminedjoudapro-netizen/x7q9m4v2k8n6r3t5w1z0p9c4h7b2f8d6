import { expect, localizedReport, test } from "./fixtures.mjs";

const features = ["repairs.dns", "optimization.snapshot", "monitoring.session", "gaming.session"];
const repairReport = {
  ...localizedReport,
  diagnostics: {
    ...localizedReport.diagnostics,
    procedures: [{
      mode: "manual", risk: "low", confidence: "medium", title: "Check the service",
      evidence: "Windows reported a stopped service.", preconditions: ["Read-only access"],
      steps: ["Open the Services console."], verification: "Confirm the expected service state."
    }]
  }
};
const sample = {
  cpu_cores: [{ group: 0, index: 0, percent: 32 }, { group: 0, index: 1, percent: 48 }],
  gpu_percent: 24, sample_window_ms: 1020
};
const optimization = {
  memory: { total_bytes: 16 * 1024 ** 3, used_bytes: 10 * 1024 ** 3, available_bytes: 6 * 1024 ** 3, load_percent: 62 },
  top: [{ name: "fixture.exe", working_set_bytes: 128 * 1024 ** 2 }],
  readable: 1, unavailable: 2,
  working_set_notice: { en: "Shared pages may appear in multiple processes." }
};

async function start(page, openSystemWorks, access, responses = {}) {
  // Wrap the fixture's bridge with explicit synthetic responses for these three commands.
  await page.addInitScript(responses => {
    const instrument = (original, owner) => async (command, args) => {
      if (!Object.hasOwn(responses, command)) return original.call(owner, command, args);
      window.testIpcCalls.push({ command, args });
      const { result, delay, error, manual } = responses[command];
      if (manual) await new Promise(resolve => { window.releaseTestSample = resolve; });
      if (delay) await new Promise(resolve => setTimeout(resolve, delay));
      if (error) throw error;
      return structuredClone(result);
    };
    const attach = bridge => {
      if (bridge?.core?.invoke) bridge.core.invoke = instrument(bridge.core.invoke, bridge.core);
      return bridge;
    };
    let bridge = attach(window.__TAURI__);
    Object.defineProperty(window, "__TAURI__", {
      configurable: true, get: () => bridge, set: value => { bridge = attach(value); }
    });
  }, responses);
  await openSystemWorks({
    language: "en", reports: [repairReport], recovery: { state: "healthy", can_repair: false },
    account: { signedIn: false, plan: access.length ? "Standard" : "Free", features: access }
  });
  await page.getByRole("button", { name: "Advanced", exact: true }).click();
}

function go(page, name) {
  return page.getByRole("navigation").getByRole("button", { name, exact: true }).click();
}

function calls(page, name) {
  return page.evaluate(name => window.testIpcCalls.filter(entry => entry.command === name), name);
}

test("free retains manual evidence while paid actions stay unavailable", async ({ page, openSystemWorks }) => {
  await start(page, openSystemWorks, []);
  await page.getByRole("button", { name: "View guided repairs", exact: true }).click();
  await page.getByText("Check the service", { exact: true }).click();
  await expect(page.getByText("Windows reported a stopped service.")).toBeVisible();
  await expect(page.getByRole("button", { name: "Clear the Windows DNS cache" })).toHaveCount(0);
  await go(page, "Optimization");
  await expect(page.getByRole("button", { name: "Measure memory" })).toHaveCount(0);
  await go(page, "Monitoring");
  await expect(page.getByRole("button", { name: "Start session" })).toHaveCount(0);
  await go(page, "Gaming analysis");
  await expect(page.getByRole("button", { name: "Start session" })).toHaveCount(0);
  expect(await calls(page, "dns_repair")).toEqual([]);
  expect(await calls(page, "optimization_snapshot")).toEqual([]);
  expect(await calls(page, "performance_sample")).toEqual([]);
});

test("DNS requires confirmation and reports independent before and after evidence", async ({ page, openSystemWorks }) => {
  await start(page, openSystemWorks, features, { dns_repair: { result: {
    state: "partial", reason: "cache_entries_observed", beforeCount: 12, afterCount: 2
  } } });
  await page.getByRole("button", { name: "View guided repairs", exact: true }).click();
  await page.getByRole("button", { name: "Clear the Windows DNS cache" }).click();
  const dialog = page.getByRole("dialog");
  await expect(dialog.getByRole("button", { name: "Cancel" })).toBeFocused();
  await page.keyboard.press("Escape");
  expect(await calls(page, "dns_repair")).toEqual([]);
  await page.getByRole("button", { name: "Clear the Windows DNS cache" }).click();
  await dialog.getByRole("button", { name: "Confirm clear" }).click();
  await expect(page.getByText("Partial result", { exact: true })).toBeVisible();
  await expect(page.getByText("12", { exact: true })).toBeVisible();
  await expect(page.getByText("2", { exact: true })).toBeVisible();
  expect(await calls(page, "dns_repair")).toEqual([{ command: "dns_repair", args: { confirmed: true } }]);
});

test("optimization shows measured memory, source limitations, and runtime denial", async ({ page, openSystemWorks }) => {
  await start(page, openSystemWorks, features, { optimization_snapshot: { result: optimization }, dns_repair: { error: "edition_required" } });
  await go(page, "Optimization");
  await page.getByRole("button", { name: "Measure memory" }).click();
  await expect(page.getByText("10 GiB", { exact: true })).toBeVisible();
  await expect(page.getByRole("cell", { name: "fixture.exe" })).toBeVisible();
  await expect(page.getByText("Shared pages may appear in multiple processes.")).toBeVisible();
  await go(page, "Repair center");
  await page.getByRole("button", { name: "Clear the Windows DNS cache" }).click();
  await page.getByRole("button", { name: "Confirm clear" }).click();
  await expect(page.getByRole("alert")).toHaveText("Your current license does not include this action.");
});

test("stopping and navigating away discard in-flight samples", async ({ page, openSystemWorks }) => {
  await start(page, openSystemWorks, features, { performance_sample: { manual: true, result: sample } });
  await go(page, "Monitoring");
  await page.getByRole("button", { name: "Start session" }).click();
  await page.getByRole("button", { name: "Stop session" }).click();
  await expect(page.getByText("Session stopped.")).toBeVisible();
  await expect(page.getByRole("button", { name: "Start session" })).toBeFocused();
  await page.evaluate(() => window.releaseTestSample());
  await expect(page.getByText("No readings for this session yet.")).toBeVisible();

  await page.getByRole("button", { name: "Start session" }).click();
  await go(page, "Gaming analysis");
  await page.evaluate(() => window.releaseTestSample());
  await expect(page.getByText("No readings for this session yet.")).toBeVisible();
  await expect(page.getByText("Frames per second", { exact: true })).toBeVisible();
  expect(await calls(page, "performance_sample")).toHaveLength(2);
  await page.getByRole("button", { name: "Start session" }).click();
  await page.evaluate(() => window.releaseTestSample());
  await expect(page.getByText("Latest reading", { exact: true })).toBeVisible();
  await expect(page.getByRole("cell", { name: "40%" })).toBeVisible();
  await expect(page.getByRole("cell", { name: "24%" })).toBeVisible();
  await page.getByRole("button", { name: "Stop session" }).click();
});

test("session stops at ten readings and keeps null values unavailable", async ({ page, openSystemWorks }) => {
  await start(page, openSystemWorks, features, { performance_sample: { result: {
    cpu_cores: null, gpu_percent: null, sample_window_ms: null
  } } });
  await page.clock.install();
  await go(page, "Monitoring");
  await page.getByRole("button", { name: "Start session" }).click();
  await page.clock.runFor(25_000);
  await expect(page.getByText("Session complete.")).toBeVisible();
  await expect(page.getByText("Windows did not return load data for this reading.")).toBeVisible();
  await expect(page.getByRole("row")).toHaveCount(11);
  expect(await calls(page, "performance_sample")).toHaveLength(10);
});
