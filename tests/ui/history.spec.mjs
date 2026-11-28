import { expect, legacyReport, localizedReport, test } from "./fixtures.mjs";

const copy = {
  fr: {
    history: "Historique", report: "Rapport d’analyse", empty: "Vos analyses enregistrées s’afficheront ici.",
    count: "1 constat", localizedTitle: "Alerte synthétique",
    localizedEvidence: "Deux observations synthétiques ont été enregistrées.",
    recovery: "Récupération", restore: "Restaurer l’historique", cancel: "Annuler",
    confirm: "Confirmer la restauration", healthy: "Historique lisible",
    done: "Historique restauré et vérifié.", historyError: "Impossible de lire les données locales."
  },
  en: {
    history: "History", report: "Scan report", empty: "Saved scans will appear here.",
    count: "1 finding", localizedTitle: "Synthetic alert",
    localizedEvidence: "Two synthetic observations were recorded.",
    recovery: "Recovery", restore: "Restore history", cancel: "Cancel",
    confirm: "Confirm restore", healthy: "Readable history", done: "History restored and verified.",
    historyError: "Unable to read local data."
  }
};

function heading(page, name) {
  return page.getByRole("heading", { level: 1, name, exact: true });
}

async function navigate(page, name) {
  await page.getByRole("navigation").getByRole("button", { name, exact: true }).press("Enter");
  await expect(heading(page, name)).toBeFocused();
}

function reportButtons(page) {
  return page.getByRole("main").locator(".report-list").getByRole("button");
}

async function assertNoHorizontalOverflow(page) {
  const widths = await page.evaluate(() => [
    document.documentElement, document.body, document.querySelector("main"),
    ...document.querySelectorAll("dialog[open]")
  ].map(({ tagName, clientWidth, scrollWidth }) => ({ tagName, clientWidth, scrollWidth })));
  for (const { tagName, clientWidth, scrollWidth } of widths) {
    expect(scrollWidth, `Horizontal overflow in ${tagName}`).toBeLessThanOrEqual(clientWidth + 1);
  }
}

for (const [language, t] of Object.entries(copy)) {
  test.describe(language, () => {
    test("shows empty history without interactive rows", async ({ page, openSystemWorks }) => {
      await openSystemWorks({ language, reports: [], recovery: { state: "missing", can_repair: false } });
      await navigate(page, t.history);
      await expect(page.getByText(t.empty, { exact: true })).toBeVisible();
      await expect(reportButtons(page)).toHaveCount(0);
      await assertNoHorizontalOverflow(page);
    });

    test("opens bilingual and legacy reports by keyboard and restores row focus", async ({ page, openSystemWorks }) => {
      await openSystemWorks({
        language, reports: [localizedReport, legacyReport], recovery: { state: "healthy", can_repair: false }
      });
      await navigate(page, t.history);
      const rows = reportButtons(page);
      await expect(rows).toHaveCount(2);
      await expect(rows.first()).toContainText(t.count);
      await expect(rows.first().locator("time")).toHaveAttribute("datetime", localizedReport.timestamp);
      await expect(rows.last().locator("time")).toHaveAttribute("datetime", legacyReport.timestamp);
      await assertNoHorizontalOverflow(page);

      await page.keyboard.press("Tab");
      await expect(rows.first()).toBeFocused();
      await page.keyboard.press("Enter");
      await expect(heading(page, t.report)).toBeFocused();
      await page.keyboard.press("Tab");
      await page.keyboard.press("Tab");
      await expect(page.locator("summary").filter({ hasText: t.localizedTitle })).toBeFocused();
      await page.keyboard.press("Space");
      await expect(page.getByText(t.localizedEvidence, { exact: true })).toBeVisible();
      await assertNoHorizontalOverflow(page);

      await page.keyboard.press("Shift+Tab");
      await page.keyboard.press("Enter");
      await expect(rows.first()).toBeFocused();
      await page.keyboard.press("Tab");
      await expect(rows.last()).toBeFocused();
      await page.keyboard.press("Space");
      await expect(heading(page, t.report)).toBeFocused();
      await page.keyboard.press("Tab");
      await page.keyboard.press("Tab");
      const legacySummary = page.locator("summary").filter({ hasText: legacyReport.diagnostics.findings[0].title });
      await expect(legacySummary).toBeFocused();
      await page.keyboard.press("Enter");
      const legacyEvidence = page.getByText(legacyReport.diagnostics.findings[0].evidence, { exact: true });
      await expect(legacyEvidence).toBeVisible();

      if (language === "fr") {
        await expect(legacySummary.getByText(legacyReport.diagnostics.findings[0].title, { exact: true }))
          .toHaveAttribute("lang", "en");
        await expect(legacyEvidence).toHaveAttribute("lang", "en");
      }
      await page.keyboard.press("Tab");
      const check = legacyReport.diagnostics.checks[0];
      await expect(page.locator("summary").filter({ hasText: check.name })).toBeFocused();
      await page.keyboard.press("Space");
      await expect(page.getByText(check.detail, { exact: true })).toBeVisible();
      await assertNoHorizontalOverflow(page);

      await page.keyboard.press("Shift+Tab");
      await page.keyboard.press("Shift+Tab");
      await page.keyboard.press("Enter");
      await expect(rows.last()).toBeFocused();
    });

    test("cancels and confirms simulated recovery with explicit keyboard consent", async ({ page, openSystemWorks }) => {
      await openSystemWorks({
        language, reports: [], backup: [legacyReport], recovery: { state: "corrupt", can_repair: true }
      });
      await expect(page.getByRole("alert")).toContainText(t.historyError);
      await navigate(page, t.recovery);
      const restore = page.getByRole("button", { name: t.restore, exact: true });
      const dialog = page.getByRole("dialog", { name: t.restore });
      const cancel = dialog.getByRole("button", { name: t.cancel });
      const repairCalls = () => page.evaluate(() => window.testIpcCalls.filter(({ command }) => command === "repair_history"));

      await page.keyboard.press("Tab");
      await page.keyboard.press("Tab");
      await page.keyboard.press("Tab");
      await page.keyboard.press("Tab");
      await expect(restore).toBeFocused();
      await page.keyboard.press("Enter");
      await expect(dialog).toBeVisible();
      await expect(dialog).toHaveAccessibleDescription(/active history file|fichier d’historique actif/);
      await expect(cancel).toBeFocused();
      await assertNoHorizontalOverflow(page);
      await page.keyboard.press("Escape");
      await expect(dialog).toBeHidden();
      await expect(restore).toBeFocused();
      expect(await repairCalls()).toEqual([]);

      await page.keyboard.press("Enter");
      await expect(cancel).toBeFocused();
      await page.keyboard.press("Space");
      await expect(dialog).toBeHidden();
      await expect(restore).toBeFocused();
      expect(await repairCalls()).toEqual([]);

      await page.keyboard.press("Enter");
      await expect(cancel).toBeFocused();
      await page.keyboard.press("Tab");
      await expect(dialog.getByRole("button", { name: t.confirm })).toBeFocused();
      await page.keyboard.press("Enter");
      await expect(dialog).toBeHidden();
      await expect(page.getByText(t.healthy, { exact: true })).toBeVisible();
      await expect(page.locator("#status")).toHaveText(t.done);
      await expect(heading(page, t.recovery)).toBeFocused();
      await expect(page.getByRole("alert")).toHaveCount(0);
      expect(await repairCalls()).toEqual([{ command: "repair_history", args: { confirmed: true } }]);
      await assertNoHorizontalOverflow(page);

      await navigate(page, t.history);
      await expect(reportButtons(page)).toHaveCount(1);
      await expect(reportButtons(page).locator("time")).toHaveAttribute("datetime", legacyReport.timestamp);
    });
  });
}
