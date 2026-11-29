import { readFile } from "node:fs/promises";
import { expect, test as base } from "@playwright/test";

const origin = "http://systemworks.test";
const config = JSON.parse(await readFile(new URL("../../tauri.conf.json", import.meta.url), "utf8"));
const catalog = JSON.parse(await readFile(new URL("../../commercial/plans.json", import.meta.url), "utf8"));
const resources = new Map([
  ["/", ["index.html", "text/html"]],
  ["/styles.css", ["styles.css", "text/css"]],
  ["/centers.css", ["centers.css", "text/css"]],
  ["/subscriptions.css", ["subscriptions.css", "text/css"]],
  ["/account.css", ["account.css", "text/css"]],
  ["/logo.svg", ["logo.svg", "image/svg+xml"]],
  ...["cleanup", "gaming-history", "service-repair", "monitoring", "centers", "subscriptions", "app", "elements", "icons", "messages", "reports", "account", "account-messages", "account-photo", "lucide"]
    .map(name => [`/${name}.js`, [`${name}.js`, "text/javascript"]])
]);

const GiB = 1024 ** 3;

const hardware = {
  cpu_name: "Synthetic CPU",
  cpu_percent: 23.5,
  memory_used_bytes: 5 * GiB,
  memory_total_bytes: 16 * GiB,
  disk_free_bytes: 65 * GiB,
  disk_total_bytes: 100 * GiB,
  gpu_name: null,
  temperature_c: null
};

export const localizedReport = {
  timestamp: "2025-01-02T12:00:00Z",
  hardware,
  diagnostics: {
    findings: [{
      id: "test.localized",
      severity: "warning",
      confidence: "high",
      cause: "undetermined",
      title: "Synthetic alert",
      evidence: "Two synthetic observations were recorded.",
      recommendation: "Review the synthetic details.",
      fr: {
        title: "Alerte synthétique",
        evidence: "Deux observations synthétiques ont été enregistrées.",
        recommendation: "Examinez les détails synthétiques."
      }
    }],
    checks: [{
      id: "test.localized-check",
      status: "review",
      name: "Synthetic monitoring",
      detail: "Synthetic test record.",
      fr: { name: "Surveillance synthétique", detail: "Enregistrement de test synthétique." }
    }]
  }
};

export const legacyReport = {
  timestamp: "2025-01-01T12:00:00Z",
  hardware,
  diagnostics: {
    findings: [{
      id: "test.legacy",
      severity: "warning",
      confidence: "medium",
      cause: "undetermined",
      title: "Synthetic legacy alert",
      evidence: `Synthetic technical record: ${"X".repeat(180)}`,
      recommendation: "Review the old test record."
    }],
    checks: [{
      id: "test.legacy-check",
      status: "unavailable",
      name: "Legacy synthetic check",
      detail: "Synthetic result unavailable."
    }]
  }
};

export const test = base.extend({
  openSystemWorks: async ({ page }, use) => {
    const unexpectedRequests = [];
    const pageErrors = [];
    page.on("pageerror", error => pageErrors.push(error.message));
    await page.route("**/*", async route => {
      const url = new URL(route.request().url());
      const file = resources.get(url.pathname);
      if (url.origin !== origin || !file) {
        unexpectedRequests.push(url.href);
        await route.abort();
        return;
      }

      const [name, mimeType] = file;
      await route.fulfill({
        body: await readFile(new URL(`../../ui/${name}`, import.meta.url)),
        contentType: mimeType,
        headers: url.pathname === "/" ? { "Content-Security-Policy": config.app.security.csp } : {}
      });
    });

    await use(async ({ language, reports, recovery, backup = [], scanResult, account: accountState }) => {
      await page.addInitScript(({ language, reports, recovery, backup, scanResult, accountState, catalog }) => {
        if (!localStorage.getItem("systemworks-ui-v1")) {
          localStorage.setItem("systemworks-ui-v1", JSON.stringify({ language, reduceMotion: true }));
        }
        window.testIpcCalls = [];
        window.testCspViolations = [];
        let account = accountState ?? {
          signedIn: false, plan: "Free", expires: null, version: "0.1.0-test",
          deviceId: "fixture-device", devices: [{ id: "fixture-device", name: "Fixture PC", current: true }]
        };
        let localProfile = null;
        function accountRequest({ action, ...payload }) {
          // Account tests use synthetic inputs and keep the state in the browser.
          if (action === "register") {
            localProfile = { username: payload.username, name: payload.name, photo: null };
            account = { ...account, ...localProfile, signedIn: true };
          } else if (action === "logout") {
            account = { ...account, signedIn: false, name: null, username: null, photo: null };
          } else if (action === "login") {
            if (localProfile?.username !== payload.username) throw "account_invalid_credentials";
            account = { ...account, ...localProfile, signedIn: true };
          } else if (action === "profile") {
            localProfile = { ...localProfile, ...payload };
            account = { ...account, ...payload };
          } else if (action === "activate") {
            if (payload.license !== "fixture-signed-license") throw "license-invalid";
            account = { ...account, plan: "Professional", expires: "2028-01-01T00:00:00Z" };
          } else if (action === "renameDevice") {
            account = { ...account, devices: account.devices.map(device => ({ ...device, name: payload.name })) };
          } else if (action === "deactivate") {
            if (payload.confirmed !== true) throw "account_invalid_request";
            account = { ...account, plan: "Free", expires: null };
          } else if (action !== "state" && action !== "password") {
            throw new Error(`Unexpected synthetic account action: ${action}`);
          }
          return structuredClone({ catalog, ...account });
        }
        document.addEventListener("securitypolicyviolation", event => {
          window.testCspViolations.push(event.blockedURI);
        });

        window.__TAURI__ = {
          core: {
            async invoke(command, args) {
              if (command === "trial") {
                window.testIpcCalls.push({ command, args });
                const { action, feature } = args.request;
                if (action === "state") return structuredClone(account.trial);
                if (action !== "start" || account.trial?.status !== "eligible" || !account.trial.options.includes(feature)) {
                  throw "trial_not_eligible";
                }
                account.trial = { ...account.trial, status: "active", feature, expires: "2028-01-01T00:30:00Z" };
                account.features = [...new Set([...(account.features ?? []), feature])];
                return structuredClone(account.trial);
              }
              if (command === "account") {
                const { password, newPassword, currentPassword, license, ...request } = args.request;
                window.testIpcCalls.push({ command, args: { request } });
                return accountRequest(args.request);
              }
              window.testIpcCalls.push({ command, args });
              if (command === "scan" && scanResult) {
                reports = [scanResult, ...reports];
                recovery = { state: "healthy", can_repair: false };
                return structuredClone(scanResult);
              }
              if (command === "history") {
                if (recovery.state === "corrupt") throw "Synthetic history checksum mismatch";
                return structuredClone(reports);
              }
              if (command === "recovery_status") return { ...recovery };
              if (command === "repair_history" && args?.confirmed === true && recovery.can_repair) {
                reports = backup;
                recovery = { state: "healthy", can_repair: false };
                return recovery;
              }
              throw new Error(`Unexpected synthetic IPC: ${command}`);
            }
          }
        };
      }, { language, reports, recovery, backup, scanResult, accountState, catalog });
      await page.goto(origin);
      await expect(page.getByRole("status").filter({ hasText: /Chargement|Loading local data/ })).toHaveCount(0);
      await expect(page.locator("html")).toHaveAttribute("lang", language);
    });

    expect(unexpectedRequests, "Only bundled UI assets may be requested").toEqual([]);
    expect(pageErrors, "Unhandled application errors").toEqual([]);
    expect(await page.evaluate(() => window.testCspViolations), "CSP violations").toEqual([]);
  }
});

export { expect };
