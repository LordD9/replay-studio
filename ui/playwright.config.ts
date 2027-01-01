/// <reference types="node" />
import { defineConfig, devices } from "@playwright/test";

const port = 5179;

export default defineConfig({
  testDir: "e2e",
  testIgnore: /theme-(?:fantasy-review|contrast)\.spec\.ts/,
  fullyParallel: true,
  forbidOnly: Boolean(process.env.CI),
  reporter: process.env.CI ? "github" : "list",
  use: { baseURL: `http://127.0.0.1:${String(port)}`, screenshot: "only-on-failure" },
  projects: [
    // iPhone 18 Pro and Pro Max: the two widths of the iPhones sold, 402 and 440 CSS px, in Safari's
    // engine. Playwright names them after the 17 line, which has the same screens. Each viewport is
    // what Safari leaves to the page: its bars take the height (681 of 874 px), and in landscape the
    // notch's safe areas take the sides (756 of 874 px).
    { name: "iphone-18-pro", use: devices["iPhone 17 Pro"] },
    { name: "iphone-18-pro-max", use: devices["iPhone 17 Pro Max"] },
    { name: "iphone-18-pro-landscape", use: devices["iPhone 17 Pro landscape"] },
    { name: "iphone-18-pro-max-landscape", use: devices["iPhone 17 Pro Max landscape"] },
    {
      name: "tablet",
      use: { viewport: { width: 768, height: 1024 }, hasTouch: true, isMobile: true },
    },
    { name: "desktop", use: { viewport: { width: 1440, height: 900 } } },
  ],
  webServer: {
    command: `npx vite --host 127.0.0.1 --port ${String(port)} --strictPort`,
    url: `http://127.0.0.1:${String(port)}`,
    reuseExistingServer: !process.env.CI,
  },
});
