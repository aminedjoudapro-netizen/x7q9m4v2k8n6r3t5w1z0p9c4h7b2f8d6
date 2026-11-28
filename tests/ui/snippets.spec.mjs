import { expect, legacyReport, localizedReport, test } from "./fixtures.mjs";

const mixedReport = structuredClone(localizedReport);
delete mixedReport.diagnostics.findings[0].fr.recommendation;
mixedReport.diagnostics.findings.push({
  id: "test.no-recommendation",
  severity: "info",
  title: "Synthetic record without advice"
});
mixedReport.diagnostics.checks[0].fr.name = "";

const labels = {
  fr: {
    overview: "Vue d’ensemble", search: "Rechercher", latest: "Dernière analyse",
    noRecommendation: "Consultez les preuves pour évaluer ce constat."
  },
  en: {
    overview: "Overview", search: "Search", latest: "Latest scan",
    noRecommendation: "Review the evidence for this finding."
  }
};

const cases = [
  {
    name: "legacy",
    report: legacyReport,
    fr: {
      title: ["Synthetic legacy alert", "en"],
      recommendation: ["Review the old test record.", "en"],
      check: ["Legacy synthetic check", "en"]
    },
    en: {
      title: ["Synthetic legacy alert", "en"],
      recommendation: ["Review the old test record.", "en"],
      check: ["Legacy synthetic check", "en"]
    }
  },
  {
    name: "bilingual",
    report: localizedReport,
    fr: {
      title: ["Alerte synthétique", "fr"],
      recommendation: ["Examinez les détails synthétiques.", "fr"],
      check: ["Surveillance synthétique", "fr"]
    },
    en: {
      title: ["Synthetic alert", "en"],
      recommendation: ["Review the synthetic details.", "en"],
      check: ["Synthetic monitoring", "en"]
    }
  },
  {
    name: "partial translations",
    report: mixedReport,
    fr: {
      title: ["Alerte synthétique", "fr"],
      recommendation: ["Review the synthetic details.", "en"],
      check: ["Synthetic monitoring", "en"]
    },
    en: {
      title: ["Synthetic alert", "en"],
      recommendation: ["Review the synthetic details.", "en"],
      check: ["Synthetic monitoring", "en"]
    }
  }
];

async function expectSnippet(locator, [text, language]) {
  await expect(locator).toHaveText(text);
  expect(await locator.evaluate(node => node.closest("[lang]")?.lang)).toBe(language);
}

async function searchFor(page, t, query) {
  await page.keyboard.press("Control+k");
  const dialog = page.getByRole("dialog", { name: t.search });
  const input = dialog.getByRole("searchbox", { name: t.search });
  await expect(input).toBeFocused();
  await page.keyboard.insertText(query);
  return dialog;
}

async function openResult(page, t, [text, language]) {
  const query = text.normalize("NFD").replace(/\p{Diacritic}/gu, "");
  const dialog = await searchFor(page, t, query);
  const result = dialog.getByRole("button", { name: text, exact: true });
  await expect(dialog.getByRole("heading", { name: t.latest })).toBeVisible();
  await expectSnippet(result, [text, language]);
  await page.keyboard.press("ArrowDown");
  await expect(result).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(dialog).toBeHidden();
  const summary = page.locator("summary").filter({ hasText: text });
  await expect(summary).toBeFocused();
  await expect(summary.locator("..")).toHaveAttribute("open", "");
}

for (const [language, t] of Object.entries(labels)) {
  for (const fixture of cases) {
    test(`${language} / ${fixture.name}: keeps the language of dashboard and search snippets`, async ({
      page, openSystemWorks
    }) => {
      const { title, recommendation, check } = fixture[language];
      await openSystemWorks({
        language, reports: [fixture.report], recovery: { state: "healthy", can_repair: false }
      });
      await page.getByRole("navigation").getByRole("button", { name: t.overview, exact: true }).press("Enter");
      await expect(page.getByRole("heading", { level: 1, name: t.overview })).toBeFocused();

      const incident = page.getByRole("button", { name: `${title[0]} ${recommendation[0]}`, exact: true });
      await expectSnippet(incident.getByText(title[0], { exact: true }), title);
      await expectSnippet(incident.getByText(recommendation[0], { exact: true }), recommendation);
      if (fixture.report === mixedReport) {
        const withoutAdvice = page.getByRole("button", { name: `Synthetic record without advice ${t.noRecommendation}`, exact: true });
        await expectSnippet(withoutAdvice.getByText("Synthetic record without advice", { exact: true }),
          ["Synthetic record without advice", "en"]);
        await expectSnippet(withoutAdvice.getByText(t.noRecommendation, { exact: true }),
          [t.noRecommendation, language]);
      }

      for (let step = 0; step < 24 && !(await incident.evaluate(node => node === document.activeElement)); step += 1) {
        await page.keyboard.press("Tab");
      }
      await expect(incident).toBeFocused();
      await page.keyboard.press("Space");
      await expect(page.locator("summary").filter({ hasText: title[0] })).toBeFocused();

      await openResult(page, t, title);
      await openResult(page, t, check);
    });
  }
}
