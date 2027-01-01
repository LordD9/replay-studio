/// <reference types="node" />
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { expect, test, type Page } from "@playwright/test";
import type { Theme } from "../src/api/generated/Theme";
import { mockApi } from "./mock";

const FROST_THEMES: readonly Theme[] = ["glass", "sakura"];
const CAPTURE_DIR = fileURLToPath(new URL("../../docs/design/theme-sakura/", import.meta.url));
const VIEWPORTS = [
  { width: 390, height: 844 },
  { width: 1440, height: 900 },
];
const SAKURA_SCREENS = [
  { name: "matches", path: "/?game=dow4", ready: /Tarsis Ultra/ },
  { name: "match", path: "/matches/dow4/S1", ready: /Overextended on the relic/ },
  { name: "settings", path: "/account/games", ready: /World of Warcraft/ },
];

async function captureSakuraScreens(page: Page) {
  mkdirSync(CAPTURE_DIR, { recursive: true });
  for (const screen of SAKURA_SCREENS) {
    for (const viewport of VIEWPORTS) {
      await page.setViewportSize(viewport);
      await page.goto(screen.path);
      await expect(page.locator("main")).toContainText(screen.ready);
      await expect(page.locator("[aria-busy=true]")).toHaveCount(0);
      await expect(page.locator("html")).toHaveAttribute("data-theme", "sakura");
      await page.evaluate(() => document.fonts.ready.then(() => undefined));
      const widths = await page.evaluate(() => ({
        viewport: window.innerWidth,
        page: document.documentElement.scrollWidth,
      }));
      expect(widths.page).toBeLessThanOrEqual(widths.viewport);
      if (screen.name === "settings") {
        const sakura = page.getByRole("radio", { name: /^Sakura/ });
        await sakura.evaluate((element) => {
          element.scrollIntoView({ block: "center" });
        });
        await expect(sakura).toBeInViewport({ ratio: 1 });
        await expect(page.getByText(/Warm frosted panels with petal pink accents/)).toBeInViewport({
          ratio: 1,
        });
      }
      await page.screenshot({
        path: join(
          CAPTURE_DIR,
          `${screen.name}-${String(viewport.width)}x${String(viewport.height)}.png`,
        ),
        animations: "disabled",
      });
    }
  }
}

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

test("neon is the theme before the player chooses one", async ({ page }) => {
  await mockApi(page);
  await page.goto("/?game=dow4");
  await expect(page.locator("main")).toContainText(/Tarsis Ultra/);
  expect(await themeOnPage(page)).toBe("neon");
});

test("a theme chosen in the settings applies at once and survives a reload", async ({ page }) => {
  await mockApi(page);
  await page.goto("/?game=dow4");
  // The stylesheet is still the default one until the app renders, so read the baseline after it does.
  await expect(page.locator("main")).toContainText(/Tarsis Ultra/);
  const neon = await surface(page);

  await page.goto("/account/games");
  await page.getByRole("radio", { name: /^Sakura/ }).click({ force: true });
  await expect(page.locator("html")).toHaveAttribute("data-theme", "sakura");
  await expect.poll(() => surface(page)).not.toBe(neon);
  expect(await page.evaluate(() => document.documentElement.style.colorScheme)).toBe("dark");

  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "sakura");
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

for (const theme of FROST_THEMES) {
  test(`${theme} frosts a card from a tablet up, and only when the system allows it`, async ({
    page,
  }) => {
    await mockApi(page, undefined, ["dow4"], {}, theme);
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

    const background = await page.evaluate(() => {
      const card = document.querySelector(".card");
      if (!card) throw new Error("Match list card not found");
      const cardStyle = getComputedStyle(card);
      return {
        cardColor: cardStyle.backgroundColor,
        cardImage: cardStyle.backgroundImage,
        glowImage: getComputedStyle(document.documentElement, "::before").backgroundImage,
      };
    });
    expect(background.cardColor).not.toBe("rgba(0, 0, 0, 0)");
    expect(background.glowImage).toContain("radial-gradient");
    if (allowed) expect(background.cardImage).toContain("linear-gradient");

    await page.setViewportSize({ width: 390, height: 844 });
    const opaque = await page.evaluate(cardFrost);
    expect(opaque).toBe("none");
  });
}

test("sakura keeps its theme glow on an accented match", async ({ page }) => {
  await mockApi(page, undefined, ["dow4"], {}, "sakura");
  await page.goto("/matches/dow4/S1");
  await expect(page.locator("main")).toContainText(/Overextended on the relic/);

  const glows = await page.evaluate(() => {
    const match = document.querySelector(".match");
    if (!match) throw new Error("Match panel not found");
    const accent = match.getAttribute("data-accent");
    if (!accent) throw new Error("Match accent not found");
    const root = document.documentElement;
    const previous = root.getAttribute("data-accent");
    root.setAttribute("data-accent", accent);
    const rootGlow = getComputedStyle(root).getPropertyValue("--glow-accent");
    const matchGlow = getComputedStyle(match).getPropertyValue("--glow-accent");
    if (previous === null) {
      root.removeAttribute("data-accent");
    } else {
      root.setAttribute("data-accent", previous);
    }
    return { rootGlow, matchGlow };
  });
  expect(glows.matchGlow).toBe(glows.rootGlow);
});

test("glass keeps the neon pink", async ({ page }) => {
  await mockApi(page, undefined, ["dow4"], {}, "glass");
  await page.goto("/?game=dow4");
  await expect(page.locator("main")).toContainText(/Tarsis Ultra/);
  expect(
    await page.evaluate(() =>
      getComputedStyle(document.documentElement).getPropertyValue("--accent").trim(),
    ),
  ).toBe("#ff2fd6");
});

test("sakura uses petal pink with a dark color scheme", async ({ page }) => {
  await mockApi(page, undefined, ["dow4"], {}, "sakura");
  await page.goto("/?game=dow4");
  await expect(page.locator("main")).toContainText(/Tarsis Ultra/);
  expect(await page.evaluate(() => document.documentElement.style.colorScheme)).toBe("dark");
  expect(await surface(page)).toBe("#382231");
  expect(
    await page.evaluate(() =>
      getComputedStyle(document.documentElement).getPropertyValue("--accent").trim(),
    ),
  ).toBe("#ff9ebb");
  if (process.env.CAPTURE) {
    await captureSakuraScreens(page);
  }
});
