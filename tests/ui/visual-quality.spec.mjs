import { expect, localizedReport, test } from "./fixtures.mjs";

const reportWith = hardware => ({
  ...localizedReport,
  hardware: { ...localizedReport.hardware, ...hardware }
});

async function openHardware(page, openSystemWorks, hardware) {
  await openSystemWorks({ language: "fr", reports: [reportWith(hardware)],
    recovery: { state: "healthy", can_repair: false } });
  await page.locator("#sidebar").getByRole("button", { name: "Matériel", exact: true }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Matériel" })).toBeVisible();
}

test("hardware scene keeps unknown devices generic and fits both window widths", async ({ page, openSystemWorks }, testInfo) => {
  await openHardware(page, openSystemWorks, { gpu_name: null, disk_models: null });
  const scene = page.locator(".swg-scene");
  await expect(scene).toHaveCount(1);
  await expect(scene).toHaveAttribute("data-gpu-type", "generic");
  await expect(scene).toHaveAttribute("data-storage-type", "generic");
  await expect(page.locator("#content")).toBeVisible();
  expect(await page.locator("#content").evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  await expect(page.getByText("Synthetic CPU")).toBeVisible();
  await expect(page.locator(".hva-generic").first()).toContainText("Image d’exemple");
  await expect(page.locator(".metric-illustrated")).toHaveCount(3);
  await page.screenshot({ path: testInfo.outputPath("hardware-generic.png") });
});

test("integrated Vega GPU is not pictured as a dedicated card", async ({ page, openSystemWorks }) => {
  await openHardware(page, openSystemWorks, {
    gpu_name: "AMD Radeon(TM) Vega 11 Graphics", disk_models: ["Generic NVMe SSD"]
  });
  const scene = page.locator(".swg-scene");
  await expect(scene).toHaveAttribute("data-gpu-type", "integrated");
  await expect(scene).toHaveAttribute("data-storage-type", "nvme");
  await expect(scene.locator(".swg-fan").first()).toBeHidden();
  await page.locator("#sidebar").getByRole("button", { name: "Vue d’ensemble", exact: true }).click();
  await expect(page.locator(".metric.gpu")).toHaveAttribute("data-hardware-form", "integrated");
  await expect(page.locator(".metric.gpu")).toContainText("AMD Radeon(TM) Vega 11 Graphics");
});

test("graphics tiers and motion controls follow user settings", async ({ page, openSystemWorks }) => {
  await openHardware(page, openSystemWorks, { gpu_name: null });
  const settings = page.locator("#sidebar").getByRole("button", { name: "Paramètres", exact: true });
  const hardware = page.locator("#sidebar").getByRole("button", { name: "Matériel", exact: true });
  await settings.click();
  await page.locator("#preference-motion").uncheck();
  await page.locator("#preference-graphicsQuality").selectOption("high");
  await hardware.click();
  await expect(page.locator(".swg-scene")).toHaveAttribute("data-quality", "high");
  await settings.click();
  await page.locator("#preference-graphicsQuality").selectOption("low");
  await hardware.click();
  await expect(page.locator(".swg-scene")).toHaveAttribute("data-quality", "low");
  await settings.click();
  await page.locator("#preference-graphicsQuality").selectOption("off");
  await hardware.click();
  await expect(page.locator(".swg-scene")).toHaveCount(0);
  await expect(page.getByText("Synthetic CPU")).toBeVisible();
  await settings.click();
  await page.locator("#preference-graphicsQuality").selectOption("high");
  await page.locator("#preference-motion").check();
  await hardware.click();
  await expect(page.locator(".swg-scene")).toHaveAttribute("data-quality", "low");
});

test("hardware focus reveals a component and leaving the route releases the scene", async ({ page, openSystemWorks }) => {
  await openHardware(page, openSystemWorks, { gpu_name: "AMD Radeon(TM) Vega 11 Graphics" });
  const scene = page.locator(".swg-scene");
  await scene.locator('[data-component="cpu"]').focus();
  await expect(scene).toHaveAttribute("data-component", "cpu");
  await expect(scene.locator(".swg-overlay-title")).toContainText("Processeur");
  await page.locator("#sidebar").getByRole("button", { name: "Vue d’ensemble", exact: true }).click();
  await expect(scene).toHaveCount(0);
  await expect(page.getByRole("heading", { level: 1, name: "Vue d’ensemble" })).toBeVisible();
});

test("four illustrated dashboard cards keep real values and keyboard details", async ({ page, openSystemWorks }, testInfo) => {
  await openSystemWorks({ language: "fr", reports: [reportWith({
    cpu_percent: 23.5, gpu_name: "AMD Radeon(TM) Vega 11 Graphics", gpu_percent: 17,
    memory_total_bytes: 16 * 2 ** 30, memory_used_bytes: 5 * 2 ** 30,
    disk_total_bytes: 100 * 2 ** 30, disk_free_bytes: 65 * 2 ** 30
  })], recovery: { state: "healthy", can_repair: false } });
  const cards = page.locator(".dashboard-snapshot .metric-illustrated");
  await expect(cards).toHaveCount(4);
  await expect(page.locator(".dashboard-snapshot .gauge")).toHaveCount(0);
  await expect(cards.nth(0)).toContainText("23,5 %");
  await expect(cards.nth(1)).toContainText("17 %");
  await page.screenshot({ path: testInfo.outputPath("dashboard-cards.png") });
  await cards.nth(0).hover();
  await expect(cards.nth(0)).toHaveClass(/hva-active/);
  await cards.nth(0).getByRole("button", { name: /Détails/ }).focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { level: 1, name: "Matériel" })).toBeVisible();
});

test("ambient WebGL never runs in low, off or reduced motion mode", async ({ page, openSystemWorks }) => {
  await openSystemWorks({ language: "fr", reports: [reportWith({})],
    recovery: { state: "healthy", can_repair: false } });
  const settings = page.locator("#sidebar").getByRole("button", { name: "Paramètres", exact: true });
  const home = page.locator("#sidebar").getByRole("button", { name: "Vue d’ensemble", exact: true });
  await settings.click();
  await page.locator("#preference-motion").uncheck();
  await page.locator("#preference-graphicsQuality").selectOption("low");
  await home.click();
  await expect(page.locator("canvas.ambient-canvas")).toHaveCount(0);
  await settings.click();
  await page.locator("#preference-graphicsQuality").selectOption("off");
  await home.click();
  await expect(page.locator("canvas.ambient-canvas")).toHaveCount(0);
  await settings.click();
  await page.locator("#preference-graphicsQuality").selectOption("high");
  await page.locator("#preference-motion").check();
  await home.click();
  await expect(page.locator("canvas.ambient-canvas")).toHaveCount(0);
});
