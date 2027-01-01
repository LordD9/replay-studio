/// <reference types="node" />
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { expect, test, type Page } from "@playwright/test";
import type { Theme } from "../src/api/generated/Theme";
import { LOSS, REVIEWED } from "../src/test/fixtures";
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
        await expect(
          page.getByText(/Light porcelain panels with deep petal accents/),
        ).toBeInViewport({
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

function colorAlpha(color: string): number {
  const alpha = /\/\s*(\d*\.?\d+)\s*\)$/.exec(color) ?? /,\s*(\d*\.?\d+)\s*\)$/.exec(color);
  if (alpha !== null) return Number(alpha[1]);
  const mixed = /^color-mix\(in\s+[^,]+,\s*[\s\S]*?(\d+(?:\.\d+)?)%,/.exec(color);
  if (mixed !== null) return Number(mixed[1]) / 100;
  throw new Error(`Cannot read alpha from computed color ${color}`);
}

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
  expect(await page.evaluate(() => document.documentElement.style.colorScheme)).toBe("light");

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
    if (theme === "sakura" && allowed) {
      const alpha = colorAlpha(background.cardColor);
      expect(alpha).toBeGreaterThanOrEqual(0.68);
      expect(alpha).toBeLessThanOrEqual(0.72);
    }

    await page.setViewportSize({ width: 390, height: 844 });
    const opaque = await page.evaluate(cardFrost);
    expect(opaque).toBe("none");
  });
}

test("sakura keeps its theme glow and softens the match shell", async ({ page }) => {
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

  const styles = await page.evaluate(() => {
    const style = (selector: string) => {
      const element = document.querySelector(selector);
      if (element === null) throw new Error(`Missing ${selector}`);
      return getComputedStyle(element);
    };
    const probeRadius = (value: string) => {
      const probe = document.createElement("div");
      probe.hidden = true;
      probe.style.borderRadius = value;
      document.body.appendChild(probe);
      const radius = getComputedStyle(probe).borderRadius;
      probe.remove();
      return radius;
    };
    const brand = style(".brand-mark");
    const button = style(".scoreboard .btn");
    const badge = style(".scoreboard .badge");
    return {
      bodyBackground: getComputedStyle(document.body).backgroundColor,
      headingTransform: style("h1").textTransform,
      brandClip: brand.clipPath,
      brandRadius: brand.borderRadius,
      buttonRadius: button.borderRadius,
      badgeRadius: badge.borderRadius,
      petalRadius: probeRadius("50% 50% 50% 0"),
      pillRadius: probeRadius("var(--radius-pill)"),
      scoreboardImage: style(".scoreboard").backgroundImage,
    };
  });
  expect(styles.bodyBackground).toBe("rgba(0, 0, 0, 0)");
  expect(styles.headingTransform).toBe("none");
  expect(styles.brandClip).toBe("none");
  expect(styles.brandRadius).toBe(styles.petalRadius);
  expect(styles.buttonRadius).toBe(styles.pillRadius);
  expect(styles.badgeRadius).toBe(styles.pillRadius);
  expect(styles.scoreboardImage).toContain("radial-gradient");

  await page.route("**/api/v1/matches/dow4/S2", (route) =>
    route.fulfill({
      contentType: "application/json",
      body: JSON.stringify({ ...REVIEWED, summary: LOSS }),
    }),
  );
  await page.goto("/matches/dow4/S2");
  await expect(page.locator(".scoreboard")).toHaveClass(/result-loss/);
  const lossImage = await page
    .locator(".scoreboard")
    .evaluate((element) => getComputedStyle(element).backgroundImage);
  expect(lossImage).toContain("radial-gradient");
  expect(lossImage).not.toBe(styles.scoreboardImage);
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

test("sakura uses deep petal pink with a light color scheme", async ({ page }) => {
  await mockApi(page, undefined, ["dow4"], {}, "sakura");
  await page.goto("/?game=dow4");
  await expect(page.locator("main")).toContainText(/Tarsis Ultra/);
  expect(await page.evaluate(() => document.documentElement.style.colorScheme)).toBe("light");
  expect(await surface(page)).toBe("#fffafc");
  expect(
    await page.evaluate(() =>
      getComputedStyle(document.documentElement).getPropertyValue("--accent").trim(),
    ),
  ).toBe("#a61e4d");
  if (process.env.CAPTURE) {
    await captureSakuraScreens(page);
  }
});
