import { writeFileSync } from "node:fs";
import { expect, test } from "@playwright/test";
import { measureRenderedContrast } from "./contrast";
import { mockApi } from "./mock";

const screens = [
  {
    name: "match list",
    path: "/?game=dow4",
    ready: /Tarsis Ultra/,
    keys: ["result:result-incomplete", "result:result-loss", "result:result-win"],
  },
  {
    name: "match page",
    path: "/matches/dow4/S1",
    ready: /Overextended on the relic/,
    keys: [
      "result:result-win",
      "coaching:tone-warn",
      "coaching:tone-good",
      "legend-text:importance-low",
      "legend-text:importance-medium",
      "legend-text:importance-high",
      "legend-swatch:importance-low",
      "legend-swatch:importance-medium",
      "legend-swatch:importance-high",
    ],
  },
] as const;

for (const screen of screens) {
  test(`high-fantasy ${screen.name} keeps painted contrast at 4.5:1`, async ({
    page,
  }, testInfo) => {
    await mockApi(page, undefined, ["dow4"], {}, "high-fantasy");
    await page.goto(screen.path);
    await expect(page.locator("main")).toContainText(screen.ready);
    await expect(page.locator("html")).toHaveAttribute("data-theme", "high-fantasy");
    await expect(page.locator('[aria-busy="true"]')).toHaveCount(0);

    const samples = await measureRenderedContrast(page);
    const reportPath = testInfo.outputPath("rendered-contrast.json");
    writeFileSync(reportPath, `${JSON.stringify(samples, null, 2)}\n`);
    await testInfo.attach("rendered-contrast", {
      path: reportPath,
      contentType: "application/json",
    });
    expect(samples.map((sample) => sample.key).sort()).toEqual([...screen.keys].sort());
    for (const sample of samples) {
      expect(
        sample.ratio,
        `${sample.key} ${sample.label}: ${sample.ratio.toFixed(3)}:1, foreground ${sample.effectiveForeground.join(",")}, background ${sample.effectiveBackground.join(",")}`,
      ).toBeGreaterThanOrEqual(4.5);
    }
  });
}
