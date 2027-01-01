import { expect, test, type Page } from "@playwright/test";
import { mockApi } from "./mock";

/**
 * The frost on the first card, `none` when the theme leaves it opaque. Safari answers
 * `prefers-reduced-transparency` a style pass late, so read it twice.
 */
const cardFrost = () => {
  const card = document.querySelector(".card") ?? document.body;
  const first = getComputedStyle(card).backdropFilter;
  return first === "none" ? getComputedStyle(card).backdropFilter : first;
};

const themeOnPage = (page: Page) => page.evaluate(() => document.documentElement.dataset.theme);
const colorScheme = (page: Page) => page.evaluate(() => document.documentElement.style.colorScheme);

/*
 * The surface colour the page actually painted. The HTML attribute can land a style pass before it,
 * so read the token after the app renders.
 */
const surface = (page: Page) =>
  page.evaluate(() =>
    getComputedStyle(document.documentElement).getPropertyValue("--color-surface").trim(),
  );

const matchGlow = (page: Page) =>
  page.evaluate(() => {
    const match = document.querySelector(".match[data-accent]");
    if (match === null) throw new Error("match accent missing");
    const style = getComputedStyle(match);
    return {
      accent: style.getPropertyValue("--accent").trim(),
      glow: style.getPropertyValue("--glow-accent").trim(),
    };
  });

test("glass is the theme before the player chooses one", async ({ page }) => {
  await mockApi(page);
  await page.goto("/?game=dow4");
  await expect(page.locator("main")).toContainText(/Tarsis Ultra/);
  expect(await themeOnPage(page)).toBe("glass");
});

test("a theme chosen in the settings applies at once and survives a reload", async ({ page }) => {
  await mockApi(page);
  await page.goto("/?game=dow4");
  // The stylesheet is still the default one until the app renders, so read the baseline after it does.
  await expect(page.locator("main")).toContainText(/Tarsis Ultra/);
  const glass = await surface(page);

  await page.goto("/account/games");
  await page.getByRole("radio", { name: /^Neon/ }).click({ force: true });
  await expect(page.locator("html")).toHaveAttribute("data-theme", "neon");
  await expect.poll(() => surface(page)).not.toBe(glass);

  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "neon");
});

for (const [theme, name, scheme] of [
  ["grimdark", /^Grimdark/, "dark"],
  ["high-fantasy", /^High fantasy/, "light"],
] as const) {
  test(`${theme} chosen in the settings applies at once and survives a reload`, async ({
    page,
  }) => {
    await mockApi(page);
    await page.goto("/account/games");
    await page.getByRole("radio", { name }).click();
    await expect(page.locator("html")).toHaveAttribute("data-theme", theme);
    await expect.poll(() => colorScheme(page)).toBe(scheme);

    await page.reload();
    await expect(page.locator("html")).toHaveAttribute("data-theme", theme);
    await expect.poll(() => colorScheme(page)).toBe(scheme);

    await page.goto("/matches/dow4/S1");
    await expect(page.locator(".match[data-accent]")).toBeVisible();
    const { accent, glow } = await matchGlow(page);
    expect(glow).toBe(`0 0 0 1px ${accent}`);
  });
}

test("glass frosts a card from a tablet up, and only when the system allows it", async ({
  page,
}) => {
  await mockApi(page);
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("/?game=dow4");
  await expect(page.locator("main")).toContainText(/Tarsis Ultra/);

  // Whether the system asks for less transparency is the runner's own setting, so the test holds the
  // stylesheet to whichever answer it gets; `conventions.test.ts` holds the media query itself.
  const allowed = await page.evaluate(
    () => matchMedia("(prefers-reduced-transparency: no-preference)").matches,
  );
  const frosted = await page.evaluate(cardFrost);
  expect(frosted.includes("blur")).toBe(allowed);

  await page.setViewportSize({ width: 390, height: 844 });
  const opaque = await page.evaluate(cardFrost);
  expect(opaque).toBe("none");
});

test("glass keeps the neon pink", async ({ page }) => {
  await mockApi(page);
  await page.goto("/?game=dow4");
  await expect(page.locator("main")).toContainText(/Tarsis Ultra/);
  expect(
    await page.evaluate(() =>
      getComputedStyle(document.documentElement).getPropertyValue("--accent").trim(),
    ),
  ).toBe("#ff2fd6");
});
