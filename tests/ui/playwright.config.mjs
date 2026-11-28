import { defineConfig } from "@playwright/test";

const executablePath = process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH;

export default defineConfig({
  testDir: ".",
  outputDir: "../../work/ui-tests",
  projects: [800, 1440].map(width => ({
    name: `chromium-${width}`,
    use: { viewport: { width, height: 820 } }
  })),
  use: {
    timezoneId: "UTC",
    serviceWorkers: "block",
    launchOptions: executablePath ? { executablePath } : {}
  }
});
