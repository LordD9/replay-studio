import { expect, test } from "@playwright/test";
import { mockApi } from "./mock";

test("every timeline tooltip stays on the screen", async ({ page }) => {
  await mockApi(page, undefined, ["dow4", "wow", "lol"]);
  await page.goto("/matches/lol/lol-20261224T170000-kayn?game=lol");
  await expect(page.getByText("Eclipse")).toBeVisible();
  const markers = page.locator(".timeline-track .tooltip-host");
  const count = await markers.count();
  expect(count).toBeGreaterThanOrEqual(5);
  const screen = await page.evaluate(() => document.documentElement.clientWidth);
  for (let i = 0; i < count; i++) {
    const marker = markers.nth(i);
    await marker.hover();
    const tooltip = marker.getByRole("tooltip");
    await expect(tooltip).toBeVisible();
    const box = await tooltip.boundingBox();
    expect(box, (await tooltip.textContent()) ?? "").not.toBeNull();
    if (box !== null) {
      expect(box.x).toBeGreaterThanOrEqual(0);
      expect(box.x + box.width).toBeLessThanOrEqual(screen);
    }
  }
});

test("every axis label stays inside the timeline", async ({ page }) => {
  await mockApi(page, undefined, ["dow4", "wow", "lol"]);
  await page.goto("/matches/lol/lol-20261224T170000-kayn?game=lol");
  const axis = page.locator(".timeline-axis");
  await expect(axis.getByText("30:00")).toBeVisible();
  const outside = await axis.evaluate((el) => {
    const { left, right } = el.getBoundingClientRect();
    return [...el.children]
      .map((label) => ({ text: label.textContent, box: label.getBoundingClientRect() }))
      .filter(({ box }) => box.left < left - 0.5 || box.right > right + 0.5)
      .map(({ text }) => text);
  });
  expect(outside).toEqual([]);
});
