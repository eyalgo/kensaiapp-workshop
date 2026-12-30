import { defineConfig } from "vitest/config";
import { playwright } from "@vitest/browser-playwright";

// testing.md's own reason for this file: "test.projects, which is what lets layers 1-3 run in
// Node while layer 4 runs in the browser." Layer 6 (architecture) is a Vitest assertion over the
// module tree, not the DOM, so it runs in the same Node project as layers 1-3.
export default defineConfig({
  test: {
    projects: [
      {
        test: {
          name: "node",
          environment: "node",
          include: [
            "tests/unit/**/*.test.ts",
            "tests/integration/**/*.test.ts",
            "tests/application/**/*.test.ts",
            "tests/architecture/**/*.test.ts",
          ],
        },
      },
      {
        test: {
          name: "ui",
          include: ["tests/ui/**/*.test.ts"],
          browser: {
            enabled: true,
            // No window of its own: Vitest's window shrinks the page to fit the screen it opens on,
            // so a screenshot's size, and what it can show of small text, would follow the machine.
            // The page is drawn whole at the widest window the tests use, at a Retina screen's scale:
            // the flag gives the page's lines that scale, deviceScaleFactor its screenshots.
            headless: true,
            provider: playwright({
              contextOptions: {
                reducedMotion: "reduce",
                viewport: { width: 1440, height: 900 },
                deviceScaleFactor: 2,
              },
              launchOptions: { args: ["--force-device-scale-factor=2"] },
            }),
            instances: [{ browser: "chromium" }],
          },
        },
      },
    ],
  },
});
