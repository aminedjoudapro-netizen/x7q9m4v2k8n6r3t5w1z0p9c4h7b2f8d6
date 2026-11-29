import { expect, test } from "./fixtures.mjs";

const accountTrigger = page => page.locator("#account-trigger");
const accountMenu = page => page.getByRole("menu");
const menuItem = (page, name) => accountMenu(page).getByRole("menuitem", { name, exact: true });
const dialog = page => page.locator("#account-dialog");
const passphrase = "a long synthetic passphrase";
const nextPassphrase = "a second synthetic passphrase";

async function openMenuItem(page, name) {
  await accountTrigger(page).click();
  await menuItem(page, name).click();
}

async function ready(openSystemWorks, page, language) {
  await openSystemWorks({ language, reports: [], recovery: { state: "missing", can_repair: false } });
  await expect(accountTrigger(page)).toHaveAccessibleName(/Free/);
}

test("guest and signed-in keyboard menus follow French settings", async ({ page, openSystemWorks }) => {
  await ready(openSystemWorks, page, "fr");
  await accountTrigger(page).press("ArrowDown");
  await expect(menuItem(page, "Se connecter")).toBeFocused();
  await page.keyboard.press("End");
  await expect(menuItem(page, "À propos de SystemWorks")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(accountTrigger(page)).toBeFocused();
  await expect(accountMenu(page)).toBeHidden();

  await accountTrigger(page).click();
  await page.getByRole("heading", { level: 1 }).click();
  await expect(accountMenu(page)).toBeHidden();
  await accountTrigger(page).click();
  await page.keyboard.press("Tab");
  await expect(accountMenu(page)).toBeHidden();

  await openMenuItem(page, "Créer un compte");
  await dialog(page).getByLabel("Identifiant", { exact: true }).fill("fixture-user");
  await dialog(page).getByLabel("Nom d’affichage").fill("Camille Test");
  await dialog(page).getByLabel("Mot de passe", { exact: true }).fill(passphrase);
  await dialog(page).getByLabel("Confirmer le mot de passe").fill(nextPassphrase);
  await dialog(page).getByRole("button", { name: "Créer un compte" }).click();
  await expect(dialog(page).getByRole("alert")).toHaveText("Les mots de passe doivent correspondre.");
  await dialog(page).getByLabel("Confirmer le mot de passe").fill(passphrase);
  await dialog(page).getByRole("button", { name: "Créer un compte" }).click();
  await expect(accountTrigger(page)).toHaveAccessibleName(/Camille Test/);
  await expect(accountTrigger(page)).toBeFocused();
  await accountTrigger(page).press("ArrowDown");
  await expect(accountMenu(page).getByRole("menuitem")).toHaveCount(10);
  await expect(menuItem(page, "Mon profil")).toBeFocused();
  await menuItem(page, "Apparence et thème").click();
  await expect(page.locator("#preference-theme")).toBeFocused();
  await page.locator("#preference-theme").selectOption("light");
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
  await openMenuItem(page, "Langue");
  await expect(page.locator("#preference-language")).toBeFocused();
  await page.locator("#preference-language").selectOption("en");
  await page.locator("#sidebar-toggle").click();
  await expect(accountTrigger(page).locator(".account-trigger-text")).toBeHidden();
  await expect(accountTrigger(page).locator(".account-avatar")).toHaveText("CT");

  await openMenuItem(page, "Sign out");
  await expect(accountTrigger(page)).toHaveAccessibleName(/Guest/);
  await openMenuItem(page, "Sign in");
  await dialog(page).getByLabel("Username").fill("wrong-user");
  await dialog(page).getByLabel("Password").fill(passphrase);
  await dialog(page).getByRole("button", { name: "Sign in" }).click();
  await expect(dialog(page).getByRole("alert")).toHaveText("The username or password is incorrect.");
  await dialog(page).getByLabel("Username").fill("fixture-user");
  await dialog(page).getByRole("button", { name: "Sign in" }).click();
  await expect(accountTrigger(page)).toHaveAccessibleName(/Camille Test/);
});

test("profile photo, password change, offline license, devices and safe support", async ({ page, openSystemWorks }) => {
  await ready(openSystemWorks, page, "en");
  await openMenuItem(page, "Activate a license");
  await dialog(page).getByLabel("Signed license text").fill("invalid");
  await dialog(page).getByRole("button", { name: "Activate a license" }).click();
  await expect(dialog(page).getByRole("alert")).toContainText("signature");
  await dialog(page).locator("input[type=file]").setInputFiles({
    name: "fixture.lic", mimeType: "text/plain", buffer: Buffer.from("fixture-signed-license")
  });
  await expect(dialog(page).getByLabel("Signed license text")).toHaveValue("fixture-signed-license");
  await dialog(page).getByRole("button", { name: "Activate a license" }).click();
  await expect(accountTrigger(page)).toHaveAccessibleName(/Guest.*Professional/);

  await openMenuItem(page, "Create an account");
  await dialog(page).getByLabel("Username").fill("fixture-user");
  await dialog(page).getByLabel("Display name").fill("Camille Test");
  await dialog(page).getByLabel("Password", { exact: true }).fill(passphrase);
  await dialog(page).getByLabel("Confirm password").fill(passphrase);
  await dialog(page).getByRole("button", { name: "Create an account" }).click();
  await expect(accountTrigger(page)).toHaveAccessibleName(/Camille Test.*Professional/);

  await openMenuItem(page, "My profile");
  await dialog(page).getByLabel("Display name").fill("Camille Changed");
  await dialog(page).locator("input[type=file]").setInputFiles({
    name: "fixture.png", mimeType: "image/png", buffer: Buffer.from("fake png")
  });
  await expect(dialog(page).getByRole("alert")).toContainText("valid PNG");
  const image = await page.evaluate(() => {
    const canvas = document.createElement("canvas");
    canvas.width = 144;
    canvas.height = 80;
    const context = canvas.getContext("2d");
    context.fillStyle = "#1555da";
    context.fillRect(0, 0, 144, 80);
    return canvas.toDataURL().split(",")[1];
  });
  await dialog(page).locator("input[type=file]").setInputFiles({
    name: "fixture.png", mimeType: "image/png", buffer: Buffer.from(image, "base64")
  });
  await expect(dialog(page).locator(".account-avatar img")).toBeVisible();
  await dialog(page).getByRole("button", { name: "Save" }).click();
  await expect(accountTrigger(page)).toHaveAccessibleName(/Camille Changed/);
  await expect.poll(() => accountTrigger(page).locator("img").evaluate(img => img.naturalWidth)).toBe(128);

  await openMenuItem(page, "Account security");
  await dialog(page).getByLabel("Current password").fill(passphrase);
  await dialog(page).getByLabel("New password").fill(nextPassphrase);
  await dialog(page).getByLabel("Confirm password").fill(nextPassphrase);
  await dialog(page).getByRole("button", { name: "Change password" }).click();
  await expect(page.locator("#account-feedback")).toContainText("Password changed.");

  await openMenuItem(page, "Subscription and billing");
  await expect(page.getByRole("heading", { level: 1, name: "Subscriptions" })).toBeFocused();
  await expect(page.locator('[data-plan="Professional"]').getByText("Current plan", { exact: true })).toBeVisible();
  await expect(page.locator(".subscriptions-summary")).toContainText("after commercial launch");

  await openMenuItem(page, "Manage devices");
  await dialog(page).getByLabel("Device name").fill("Fixture renamed");
  await dialog(page).getByRole("button", { name: "Rename device" }).click();
  await openMenuItem(page, "Manage devices");
  await expect(dialog(page).getByLabel("Device name")).toHaveValue("Fixture renamed");
  await dialog(page).getByRole("button", { name: "Remove activation" }).click();
  await expect(dialog(page).getByRole("button", { name: "Cancel" })).toBeFocused();
  await dialog(page).getByRole("button", { name: "Cancel" }).click();
  await expect(dialog(page).getByRole("button", { name: "Remove activation" })).toBeFocused();
  await dialog(page).getByRole("button", { name: "Remove activation" }).click();
  await dialog(page).getByRole("button", { name: "Confirm removal" }).click();
  await expect(accountTrigger(page)).toHaveAccessibleName(/Free/);

  await openMenuItem(page, "Help and support");
  const summary = await dialog(page).getByLabel("Application summary").inputValue();
  expect(summary).toContain("0.1.0-test");
  expect(summary).not.toMatch(/Camille|fixture-device|fixture-user/);
  await dialog(page).getByRole("button", { name: "Copy summary" }).click();
  await expect(dialog(page).getByRole("status")).toContainText(/copied|text is selected/);
  await dialog(page).getByRole("button", { name: "Close" }).click();
  await openMenuItem(page, "About SystemWorks");
  await expect(dialog(page)).toContainText("0.1.0-test");
});
