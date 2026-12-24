import { expect, test, type Page } from "@playwright/test";
import { mockApi } from "./mock";

const PINK = "#ff2fd6";
const GOLD = "#ffc233";

const accentOnPage = (page: Page) =>
  page.evaluate(() =>
    getComputedStyle(document.documentElement).getPropertyValue("--accent").trim(),
  );

test("both games are pink by default", async ({ page }) => {
  await mockApi(page, undefined, ["dow4", "wow"]);
  await page.goto("/?game=dow4");
  await expect(page.locator("main")).toContainText(/Tarsis Ultra/);
  expect(await accentOnPage(page)).toBe(PINK);

  await page.goto("/?game=wow");
  await expect(page.locator("main")).toContainText(/Blinding Vale/);
  expect(await accentOnPage(page)).toBe(PINK);
});

test("a colour chosen for World of Warcraft stays on it, not on Dawn of War IV, after a reload", async ({
  page,
}) => {
  await mockApi(page, undefined, ["dow4", "wow"]);
  await page.goto("/account/games");
  await page.getByRole("radio", { name: "Gold, World of Warcraft" }).click({ force: true });
  await expect(page.getByRole("radio", { name: "Gold, World of Warcraft" })).toBeChecked();

  await page.goto("/?game=wow");
  await expect(page.locator("main")).toContainText(/Blinding Vale/);
  expect(await accentOnPage(page)).toBe(GOLD);

  await page.goto("/?game=dow4");
  await expect(page.locator("main")).toContainText(/Tarsis Ultra/);
  expect(await accentOnPage(page)).toBe(PINK);

  await page.goto("/?game=wow");
  await page.reload();
  await expect(page.locator("main")).toContainText(/Blinding Vale/);
  expect(await accentOnPage(page)).toBe(GOLD);
});
