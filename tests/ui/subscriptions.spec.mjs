import { expect, test } from "./fixtures.mjs";

const names = ["Free", "Standard", "Advanced", "Professional", "Business Standard", "Business Premium", "Enterprise"];
const FR_MONTH = ["0 €", "3,99 €", "6,99 €", "14,99 €", "49,99 €", "149,99 €", "Sur devis"];
const FR_YEAR = ["0 €", "29,99 €", "49,99 €", "99,99 €", "499 €", "1 499 €", "Sur devis"];
const EN_MONTH = ["€0", "€3.99", "€6.99", "€14.99", "€49.99", "€149.99", "By quote"];
const EN_YEAR = ["€0", "€29.99", "€49.99", "€99.99", "€499", "€1,499", "By quote"];
const standard = ["repairs.dns", "optimization.snapshot", "monitoring.session", "gaming.session"];
const matrix = {
  Free: [], Standard: standard, Advanced: [...standard, "monitoring.background"],
  Professional: [...standard, "monitoring.background", "diagnostics.advanced"],
  "Business Standard": standard, "Business Premium": standard, Enterprise: standard
};

function rail(page, name) {
  return page.locator("#sidebar").getByRole("button", { name, exact: true });
}

async function open(openSystemWorks, language, accountState, overrides = {}) {
  await openSystemWorks({ language, reports: [], recovery: { state: "missing", can_repair: false },
    account: { signedIn: false, plan: "Free", planFeatures: matrix, features: [], ...accountState }, ...overrides });
}

async function expectPrices(page, title, monthly, annual) {
  const target = page.getByRole("heading", { level: 1, name: title });
  await expect(target).toBeVisible();
  const cards = page.locator("[data-plan]");
  await expect(cards).toHaveCount(7);
  await expect(cards.locator("h2")).toHaveText(names);
  const table = page.getByRole("table", { name: /Compare plans|Comparer les offres/ });
  const values = table.locator("tbody tr").locator("td");
  const normalized = values => values.map(value => value.replace(/[\u00a0\u202f]/g, " "));
  await expect.poll(async () => normalized(await values.allTextContents()).slice(0, 14))
    .toEqual([...monthly, ...annual]);
}

test("French catalog, exact prices, keyboard period and local license history", async ({ page, openSystemWorks }) => {
  await open(openSystemWorks, "fr", {
    signedIn: true, plan: "Advanced", name: "Compte de test",
    expires: new Date(Date.now() + 4 * 24 * 60 * 60 * 1000).toISOString(),
    licenseHistory: [{ plan: "Professional", expires: "2027-12-15T00:00:00Z", deviceId: "not-for-display" }]
  });
  await rail(page, "Abonnements").press("Enter");
  await expectPrices(page, "Abonnements", FR_MONTH, FR_YEAR);
  await expect(page.locator('[data-plan="Advanced"]').getByText("Offre actuelle")).toBeVisible();
  await expect(page.getByText("Cette licence expire prochainement.")).toBeVisible();
  await expect(page.getByRole("table", { name: "Historique des licences" })).toContainText("Professional");
  await expect(page.getByText("not-for-display")).toHaveCount(0);
  await page.getByRole("radio", { name: "Mensuel" }).press("ArrowRight");
  await expect(page.getByRole("radio", { name: "Annuel" })).toBeChecked();
  await expect(page.locator(".subscriptions-grid")).toHaveAttribute("data-period", "annual");
  expect(await page.locator("#content").evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);

  await page.getByRole("button", { name: "Détails · Enterprise" }).click();
  await expect(page.getByRole("dialog", { name: "Enterprise" })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("button", { name: "Détails · Enterprise" })).toBeFocused();
  await page.locator("#account-trigger").click();
  await page.getByRole("menuitem", { name: "Abonnement et facturation" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Abonnements" })).toBeFocused();
});

test("English catalog, light theme, activation refresh and locked navigation", async ({ page, openSystemWorks }) => {
  await open(openSystemWorks, "en", { licenseStatus: "expired" });
  await rail(page, "Settings").click();
  await page.locator("#preference-theme").selectOption("light");
  await rail(page, "Optimization").click();
  await expect(page.getByText("Minimum plan · Standard")).toBeVisible();
  await page.getByRole("button", { name: "View subscriptions" }).click();
  await expectPrices(page, "Subscriptions", EN_MONTH, EN_YEAR);
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
  await expect(page.locator('[data-plan="Free"]').getByText("Current plan")).toBeVisible();
  await expect(page.getByText("License expired", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Activate a license" }).click();
  const dialog = page.locator("#account-dialog");
  await dialog.getByLabel("Signed license text").fill("fixture-signed-license");
  await dialog.getByRole("button", { name: "Activate a license" }).click();
  await expect(page.locator('[data-plan="Professional"]').getByText("Current plan")).toBeVisible();
  await expect(page.locator("#subscriptions-activate")).toBeFocused();
});

test("offers only eligible read-only trials and refreshes the active right", async ({ page, openSystemWorks }) => {
  await open(openSystemWorks, "en", { trial: {
    status: "eligible", feature: null, expires: null, options: ["monitoring.session"], durationSeconds: 1800
  } });
  await rail(page, "Optimization").click();
  await expect(page.getByRole("button", { name: "Try for free" })).toHaveCount(0);
  await rail(page, "Monitoring").click();
  await expect(page.getByText("One trial on this device · 30 min · read-only measurements")).toBeVisible();
  await page.getByRole("button", { name: "Try for free" }).click();
  await expect(page.getByRole("button", { name: "Start session" })).toBeVisible();
  await rail(page, "Subscriptions").click();
  await expect(page.getByRole("heading", { name: "Trial in progress" })).toBeVisible();
  expect(await page.evaluate(() => window.testIpcCalls.filter(entry => entry.command === "trial")))
    .toEqual([{ command: "trial", args: { request: { action: "start", feature: "monitoring.session" } } }]);
});
