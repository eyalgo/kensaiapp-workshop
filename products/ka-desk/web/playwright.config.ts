import { defineConfig, devices } from "@playwright/test";

// testing.md: "Layer 5 is Playwright, and it drives the built output rather than the dev server."
// Here the built output is the test build of ADR-0009, which `test-build.ts` builds once in the
// global setup and starts for each test. `timeout` is the suite's one hang limit.
export default defineConfig({
  testDir: "tests/e2e",
  globalSetup: "./tests/e2e/support/test-build.ts",
  timeout: 180_000,
  expect: { timeout: 0 },
  workers: 1,
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
});
