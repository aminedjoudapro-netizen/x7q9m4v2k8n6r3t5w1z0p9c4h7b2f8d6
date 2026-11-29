import assert from "node:assert/strict";
import { mkdir, readFile, realpath } from "node:fs/promises";
import { createRequire } from "node:module";
import { isAbsolute, relative, resolve } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { installEditionFixture } from "../editions/fixture.mjs";

const require = createRequire(new URL("../ui/package.json", import.meta.url));
const { chromium, expect } = require("@playwright/test");
expect.configure({ timeout: 3000 });

const project = fileURLToPath(new URL("../../", import.meta.url));
const origin = "http://systemworks.test";
const config = JSON.parse(await readFile(resolve(project, "tauri.conf.json"), "utf8"));
const ui = await realpath(resolve(project, "ui"));
const contentTypes = { css: "text/css", html: "text/html", js: "text/javascript", svg: "image/svg+xml" };
const translations = {
  fr: {
    skip: "Aller au contenu", diagnostics: "Diagnostics", critical: "Alerte critique synthétique",
    evidence: "Détail critique synthétique visible sans licence."
  },
  en: {
    skip: "Skip to content", diagnostics: "Diagnostics", critical: "Synthetic critical alert",
    evidence: "Synthetic critical evidence remains visible without a license."
  }
};
const syntheticReport = {
  timestamp: "2026-01-02T12:00:00Z",
  hardware: {
    cpu_name: "Synthetic CPU", cpu_percent: 23.5, memory_used_bytes: 4_000_000_000,
    memory_total_bytes: 16_000_000_000, disk_total_bytes: 100_000_000_000, disk_free_bytes: 60_000_000_000,
    gpu_name: null, temperature_c: null
  },
  diagnostics: {
    findings: [{
      id: "test.free.critical", severity: "critical", confidence: "high", cause: "undetermined",
      title: translations.en.critical, evidence: translations.en.evidence,
      recommendation: "Read the synthetic evidence.",
      fr: { title: translations.fr.critical, evidence: translations.fr.evidence, recommendation: "Lisez les éléments synthétiques." }
    }],
    checks: [],
    procedures: []
  }
};

let browser;
before(async () => {
  browser = await chromium.launch({ executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH });
});
after(async () => browser?.close());

async function serveBundledAssets(page, unexpectedRequests) {
  await page.route("**/*", async route => {
    const url = new URL(route.request().url());
    const request = url.pathname === "/" ? "index.html" : url.pathname.slice(1);
    const type = contentTypes[request.split(".").at(-1)];
    if (url.origin === origin && Object.hasOwn(contentTypes, request.split(".").at(-1))
        && /^[\w./-]+$/.test(request) && !request.split("/").includes("..")) {
      const path = await realpath(resolve(ui, request)).catch(() => null);
      if (path && !isAbsolute(relative(ui, path)) && !relative(ui, path).startsWith("..")) {
        await route.fulfill({
          body: await readFile(path),
          contentType: type,
          headers: request === "index.html" ? { "Content-Security-Policy": config.app.security.csp } : {}
        });
        return;
      }
    }
    unexpectedRequests.push(url.href);
    await route.abort();
  });
}

async function checkWidth(page) {
  assert.equal(await page.evaluate(() => {
    const root = document.documentElement;
    const main = document.querySelector("main");
    return root.scrollWidth > root.clientWidth || main.scrollWidth > main.clientWidth;
  }), false, "Unexpected horizontal overflow");
}

for (const language of ["fr", "en"]) {
  for (const theme of ["dark", "light"]) {
    for (const [width, height, scale] of [[800, 820, 1.5], [1225, 864, 1]]) {
      test(`${language} ${theme}, ${width}×${height} DPR ${scale}: keyboard and Free critical details`, async () => {
        const context = await browser.newContext({
          viewport: { width, height }, deviceScaleFactor: scale, timezoneId: "UTC", serviceWorkers: "block",
          reducedMotion: "reduce"
        });
        try {
          const page = await context.newPage();
          const requests = [];
          const pageErrors = [];
          page.on("pageerror", error => pageErrors.push(error.message));
          await serveBundledAssets(page, requests);
          await page.addInitScript(installEditionFixture, { language, theme, report: syntheticReport });
          await page.goto(origin);
          const copy = translations[language];
          await expect(page.locator("html")).toHaveAttribute("lang", language);
          await expect(page.locator("html")).toHaveAttribute("data-theme", theme);
          assert.equal(await page.evaluate(() => devicePixelRatio), scale);
          await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
          await expect(page.locator("#account-trigger")).toHaveAccessibleName(/Free/);
          await checkWidth(page);

          await page.keyboard.press("Tab");
          await expect(page.getByRole("link", { name: copy.skip })).toBeFocused();
          await page.keyboard.press("Enter");
          await expect(page.getByRole("main")).toBeFocused();

          const nav = page.locator("#sidebar").getByRole("button", { name: copy.diagnostics, exact: true });
          await nav.focus();
          await page.keyboard.press("Enter");
          await expect(page.getByRole("heading", { level: 1 })).toHaveText(copy.diagnostics);
          await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
          const critical = page.locator("summary").filter({ hasText: copy.critical });
          await expect(critical).toBeVisible();
          await critical.focus();
          await page.keyboard.press("Enter");
          await expect(page.getByText(copy.evidence, { exact: true })).toBeVisible();
          await checkWidth(page);

          const { effects, cspViolations } = await page.evaluate(() => window.editionTest);
          assert.deepEqual(effects, { samples: 0, repairs: 0, snapshots: 0 });
          assert.deepEqual(cspViolations, []);
          assert.deepEqual(pageErrors, []);
          assert.deepEqual(requests, []);
        } finally {
          await context.close();
        }
      });
    }
  }
}

for (const [width, height] of [[1280, 720], [1366, 768], [1920, 1080], [2560, 1440]]) {
  for (const scale of [1, 1.25, 1.5]) {
    test(`home at ${width}×${height}, simulated scale ${scale}`, async () => {
      const context = await browser.newContext({
        viewport: { width: Math.floor(width / scale), height: Math.floor(height / scale) },
        deviceScaleFactor: scale, timezoneId: "UTC", serviceWorkers: "block", reducedMotion: "reduce"
      });
      try {
        const page = await context.newPage();
        const requests = [];
        const errors = [];
        page.on("pageerror", error => errors.push(error.message));
        await serveBundledAssets(page, requests);
        const language = scale === 1.25 ? "en" : "fr";
        const theme = scale === 1.25 ? "light" : "dark";
        const report = scale === 1 ? null : syntheticReport;
        await page.addInitScript(installEditionFixture, { language, theme, report });
        await page.goto(origin);
        await expect(page.locator(".brief-actions .button").first()).toBeEnabled();
        await expect(page.locator(".pc-brief")).toBeVisible();
        const directory = process.env.SYSTEMWORKS_CAPTURE_DIR;
        for (const mode of ["simple", "advanced"]) {
          await page.locator("#mode-" + mode).click();
          await expect(page.locator("html")).toHaveAttribute("data-mode", mode);
          await checkWidth(page);
          const toolbarFits = await page.locator("#toolbar").evaluate(node => node.scrollWidth <= node.clientWidth);
          assert.equal(toolbarFits, true, "Toolbar controls must fit the window");
          const brandFits = await page.locator(".brand-name").evaluate(node =>
            node.getBoundingClientRect().right <= node.closest(".sidebar").getBoundingClientRect().right);
          assert.equal(brandFits, true, "Brand must fit the rail");
          const scan = page.getByRole("button", { name: language === "fr" ? "Lancer une analyse" : "Run a scan", exact: true });
          await expect(scan).toBeInViewport({ ratio: 1 });
          if (directory) {
            await mkdir(directory, { recursive: true });
            await page.screenshot({ path: resolve(directory, `${mode}-${width}x${height}-${scale}.png`) });
          }
        }
        assert.deepEqual(requests, []);
        assert.deepEqual(errors, []);
        assert.deepEqual(await page.evaluate(() => window.editionTest.cspViolations), []);
      } finally {
        await context.close();
      }
    });
  }
}
