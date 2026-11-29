import { expect, localizedReport, test } from "./fixtures.mjs";

const simple = page => page.getByRole("button", { name: "Simple", exact: true });
const advanced = page => page.getByRole("button", { name: "Advanced", exact: true });

test("first scan is standard and results lead to free evidence", async ({ page, openSystemWorks }) => {
  await openSystemWorks({ language: "en", reports: [], recovery: { state: "missing", can_repair: false },
    scanResult: localizedReport, account: { features: ["diagnostics.advanced"] } });
  await expect(simple(page)).toHaveAttribute("aria-pressed", "true");
  await expect(page.getByRole("heading", { name: "Run your first PC check" })).toBeVisible();
  await expect(page.getByLabel("Scan level")).toHaveCount(0);
  await expect(page.getByRole("navigation").getByRole("button", { name: "Hardware" })).toHaveCount(0);
  await advanced(page).press("Enter");
  await page.getByLabel("Scan level").selectOption("custom");
  await simple(page).press("Enter");
  await expect(simple(page)).toBeFocused();
  await page.getByRole("button", { name: "Run a scan", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Items need a closer look" })).toBeVisible();
  await expect(page.locator(".brief-facts time")).toHaveAttribute("datetime", localizedReport.timestamp);
  expect(await page.evaluate(() => window.testIpcCalls.filter(call => call.command === "scan")))
    .toEqual([{ command: "scan", args: { level: "standard", groups: [] } }]);
  await page.getByRole("button", { name: /Synthetic alert Review the synthetic details/ }).press("Enter");
  await expect(page.locator("#finding-0 summary")).toBeFocused();
  await expect(page.getByText("Two synthetic observations were recorded.")).toBeVisible();
});

test("advanced workspace survives reload and simple restores an accessible home", async ({ page, openSystemWorks }) => {
  await openSystemWorks({ language: "en", reports: [], recovery: { state: "missing", can_repair: false } });
  await advanced(page).click();
  await page.reload();
  await expect(advanced(page)).toHaveAttribute("aria-pressed", "true");
  await page.getByRole("navigation").getByRole("button", { name: "Gaming analysis" }).press("Enter");
  await simple(page).press("Enter");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Overview");
  await expect(simple(page)).toBeFocused();
  expect(await page.evaluate(() => window.testIpcCalls.filter(call => /scan|repair|performance_sample/.test(call.command)))).toEqual([]);
});

test("unavailable history cannot look like first use", async ({ page, openSystemWorks }) => {
  await openSystemWorks({ language: "en", reports: [], recovery: { state: "corrupt", can_repair: true } });
  await expect(page.getByRole("heading", { name: "History unavailable" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Run your first PC check" })).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Retry loading history" })).toBeVisible();
  await page.locator(".brief-actions").getByRole("button", { name: "Check history" }).click();
  await expect(page.getByRole("button", { name: "Restore history", exact: true })).toBeVisible();
});

test("a service finding and partial coverage are visible on Free", async ({ page, openSystemWorks }) => {
  const report = { ...localizedReport, diagnostics: { findings: [], checks: [{ name: "Network", status: "ok" }],
    service_plan: { items: [{ service: "BITS", exit: 5 }], unavailable: [{ service: "wuauserv", code: 5 }] } } };
  await openSystemWorks({ language: "en", reports: [report], recovery: { state: "healthy", can_repair: false } });
  await expect(page.getByRole("heading", { name: "Items need a closer look" })).toBeVisible();
  await expect(page.locator(".brief-facts")).toContainText("1 of 2");
  await page.getByRole("button", { name: "Services to review · BITS" }).click();
  await expect(page.getByText("BITS · stopped, Windows code 5")).toBeVisible();
  await expect(page.getByText("Some services could not be checked.")).toBeVisible();
  await expect(page.getByRole("button", { name: "Repair selected services" })).toHaveCount(0);
});
