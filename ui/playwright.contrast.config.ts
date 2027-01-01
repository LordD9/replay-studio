import { defineConfig } from "@playwright/test";
import review from "./playwright.fantasy-review.config";

export default defineConfig({
  ...review,
  testMatch: "theme-contrast.spec.ts",
});
