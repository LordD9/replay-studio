import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { expect, test } from "@playwright/test";
import { mockApi } from "./mock";

const captureDir = join("..", "docs", "design", "theme-fantasy");
mkdirSync(captureDir, { recursive: true });

const themes = ["grimdark", "high-fantasy"] as const;
const screens = [
  { name: "match-list", path: "/?game=dow4", ready: /Tarsis Ultra/ },
  { name: "match-page", path: "/matches/dow4/S1", ready: /Overextended on the relic/ },
  { name: "settings", path: "/account/games", ready: /World of Warcraft/ },
] as const;

for (const theme of themes) {
  for (const screen of screens) {
    test(`${theme} ${screen.name}`, async ({ page }, testInfo) => {
      await mockApi(page, undefined, ["dow4"], {}, theme);
      await page.goto(screen.path);
      await expect(page.locator("main")).toContainText(screen.ready);
      await expect(page.locator("html")).toHaveAttribute("data-theme", theme);
      await page.evaluate(async () => {
        await document.fonts.ready;
      });
      await expect(page.locator('[aria-busy="true"]')).toHaveCount(0);

      await page.screenshot({
        path: join(captureDir, `${testInfo.project.name}-${theme}-${screen.name}.png`),
        fullPage: true,
        animations: "disabled",
      });
    });
  }
}
