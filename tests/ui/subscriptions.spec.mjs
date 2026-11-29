import { expect, localizedReport, test } from "./fixtures.mjs";

const names = ["Free", "Standard", "Advanced", "Professional", "Business Standard", "Business Premium", "Enterprise"];
const FR_MONTH = ["0 €", "3,99 €", "6,99 €", "14,99 €", "49,99 €", "149,99 €", "Sur devis"];
const FR_YEAR = ["0 €", "29,99 €", "49,99 €", "99,99 €", "499 €", "1 499 €", "Sur devis"];
const EN_MONTH = ["€0", "€3.99", "€6.99", "€14.99", "€49.99", "€149.99", "By quote"];
const EN_YEAR = ["€0", "€29.99", "€49.99", "€99.99", "€499", "€1,499", "By quote"];
const FR_SAVINGS = ["0 €", "17,89 €", "33,89 €", "79,89 €", "100,88 €", "300,88 €", "—"];
const EN_SAVINGS = ["€0", "€17.89", "€33.89", "€79.89", "€100.88", "€300.88", "—"];
const standard = ["repairs.services", "repairs.dns", "optimization.snapshot", "monitoring.session", "gaming.session"];
const matrix = {
  Free: [], Standard: standard, Advanced: [...standard, "diagnostics.deep", "optimization.cleanup", "monitoring.background"],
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

async function expectPrices(page, title, monthly, annual, savings) {
  const target = page.getByRole("heading", { level: 1, name: title });
  await expect(target).toBeVisible();
  const cards = page.locator("[data-plan]");
  const table = page.getByRole("table", { name: /Compare plans|Comparer les offres/ });
  const values = table.locator("tbody tr").locator("td");
  const normalized = values => values.map(value => value.replace(/[\u00a0\u202f]/g, " "));
  const personal = title === "Abonnements" ? "Particuliers" : "Individuals";
  const business = title === "Abonnements" ? "Entreprises" : "Businesses";
  for (const [label, start, end] of [[personal, 0, 4], [business, 4, 7]]) {
    await page.getByRole("radio", { name: label }).check();
    await expect(cards).toHaveCount(end - start);
    await expect(cards.locator("h3")).toHaveText(names.slice(start, end));
    await expect.poll(async () => normalized(await values.allTextContents()).slice(0, 3 * (end - start)))
      .toEqual([...monthly.slice(start, end), ...annual.slice(start, end), ...savings.slice(start, end)]);
  }
  await page.getByRole("radio", { name: business }).press("ArrowLeft");
  await expect(page.getByRole("radio", { name: personal })).toBeChecked();
}

test("French catalog, exact prices, keyboard period and local license history", async ({ page, openSystemWorks }) => {
  await open(openSystemWorks, "fr", {
    signedIn: true, plan: "Advanced", name: "Compte de test",
    expires: new Date(Date.now() + 4 * 24 * 60 * 60 * 1000).toISOString(),
    licenseHistory: [{ plan: "Professional", expires: "2027-12-15T00:00:00Z", deviceId: "not-for-display" }]
  });
  await page.getByRole("button", { name: "Avancé", exact: true }).click();
  await rail(page, "Abonnements").press("Enter");
  await expectPrices(page, "Abonnements", FR_MONTH, FR_YEAR, FR_SAVINGS);
  await expect(page.locator('[data-plan="Advanced"]').getByText("Offre actuelle")).toBeVisible();
  await expect(page.locator('[data-plan="Advanced"]').getByText("Nettoyage des copies temporaires de rapports")).toBeVisible();
  await expect(page.getByText("Cette licence expire prochainement.")).toBeVisible();
  await expect(page.getByRole("table", { name: "Historique des licences" })).toContainText("Professional");
  await expect(page.getByText("not-for-display")).toHaveCount(0);
  await page.getByRole("radio", { name: "Mensuel" }).press("ArrowRight");
  await expect(page.getByRole("radio", { name: "Annuel" })).toBeChecked();
  await expect(page.locator(".subscriptions-grid")).toHaveAttribute("data-period", "annual");
  await expect(page.locator('[data-plan="Professional"] .plan-savings')).toContainText("79,89");
  await expect(page.locator('[data-plan="Advanced"]')).toContainText("Disponible à partir de cette offre");
  expect(await page.locator("#content").evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);

  await page.getByRole("radio", { name: "Particuliers" }).press("ArrowRight");
  await expect(page.getByRole("radio", { name: "Entreprises" })).toBeChecked();
  await page.getByRole("button", { name: "Détails · Enterprise" }).click();
  await expect(page.getByRole("dialog", { name: "Enterprise" })).toBeVisible();
  await expect(page.locator('[data-plan="Enterprise"] .plan-savings')).toHaveCount(0);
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
  await page.getByRole("button", { name: "Advanced", exact: true }).click();
  await rail(page, "Optimization").click();
  await expect(page.getByText("Minimum plan · Standard")).toBeVisible();
  await page.getByRole("button", { name: "View subscriptions" }).click();
  await expectPrices(page, "Subscriptions", EN_MONTH, EN_YEAR, EN_SAVINGS);
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
  await expect(page.locator('[data-plan="Free"]').getByText("Current plan")).toBeVisible();
  await expect(page.getByText("License expired", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Details · Professional" }).click();
  await page.getByRole("dialog", { name: "Professional" }).getByRole("button", { name: "Activate a license" }).click();
  const dialog = page.locator("#account-dialog");
  await dialog.getByLabel("Signed license text").fill("fixture-signed-license");
  await dialog.getByRole("button", { name: "Activate a license" }).click();
  await expect(page.locator('[data-plan="Professional"]').getByText("Current plan")).toBeVisible();
  await expect(page.getByRole("button", { name: "Details · Professional" })).toBeFocused();
});

test("dashboard keeps four hardware cards and the health evidence visible", async ({ page, openSystemWorks }) => {
  await open(openSystemWorks, "en", {}, { reports: [localizedReport] });
  await page.getByRole("button", { name: "Advanced", exact: true }).click();
  const snapshot = page.locator(".dashboard-snapshot");
  await expect(snapshot.locator(".metric")).toHaveCount(4);
  await expect(snapshot.locator(".health-panel")).toBeVisible();
  await expect(snapshot.locator(".gauge")).toHaveCount(4);
  expect(await page.locator("#content").evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  await expect(page.locator(".dashboard-shortcuts").getByRole("button")).toHaveCount(3);
});

test("offers only eligible read-only trials and refreshes the active right", async ({ page, openSystemWorks }) => {
  await open(openSystemWorks, "en", { trial: {
    status: "eligible", feature: null, expires: null, options: ["monitoring.session"], durationSeconds: 1800
  } });
  await page.getByRole("button", { name: "Advanced", exact: true }).click();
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
