/// <reference types="node" />
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { expect, test, type Page } from "@playwright/test";
import type { Theme } from "../src/api/generated/Theme";
import type { DesktopState } from "../src/api/generated/DesktopState";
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
const PHONE_LOCALES = [
  {
    locale: "en",
    login: /Log in to see your replays/,
    setup: /Welcome to Replay Studio/,
  },
  {
    locale: "fr",
    login: /Connectez-vous pour voir vos replays/,
    setup: /Bienvenue dans Replay Studio/,
  },
] as const;
const PETAL_LAYERS = [
  { selector: "html", pseudo: "::after" },
  { selector: "body", pseudo: "::before" },
  { selector: "body", pseudo: "::after" },
] as const;
const PETAL_MEDIA_ALLOWED = {
  wide: true,
  fine: true,
  coarse: false,
  transparency: true,
  reducedTransparency: false,
  motion: true,
  reducedMotion: false,
};
const DESKTOP_SETUP = {
  settings: null,
  settings_error: null,
  token: "none",
  detected: { gallery: null, logs: { dow4: { path: null, exists: false } } },
  error: null,
  failures: [],
  version: "0.3.0",
  pickup_miss: null,
  suggestions: [],
} satisfies DesktopState;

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
        animations: "allow",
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

async function petalStyles(page: Page) {
  return page.evaluate((layers) => {
    const metadata = new Set(["composite", "computedOffset", "easing", "offset"]);
    return layers.map(({ selector, pseudo }) => {
      const element = document.querySelector(selector);
      if (element === null) throw new Error(`Missing ${selector}`);
      const style = getComputedStyle(element, pseudo);
      const animations = document.getAnimations().flatMap((animation) => {
        const effect = animation.effect;
        return effect instanceof KeyframeEffect &&
          effect.target === element &&
          effect.pseudoElement === pseudo
          ? [animation]
          : [];
      });
      const frames = animations.flatMap((animation) =>
        animation.effect instanceof KeyframeEffect ? animation.effect.getKeyframes() : [],
      );
      const opacities = frames.map((frame) => Number(frame.opacity)).filter(Number.isFinite);
      const properties = [
        ...new Set(
          frames.flatMap((frame) =>
            Object.keys(frame).filter((property) => !metadata.has(property)),
          ),
        ),
      ].sort();
      const bounds = animations.flatMap((animation) => {
        const effect = animation.effect;
        if (!(effect instanceof KeyframeEffect)) return [];
        const timing = effect.getTiming();
        const delay = Number(timing.delay);
        const duration = Number(timing.duration);
        animation.pause();
        return [0, 0.25, 0.5, 0.75, 1].map((fraction) => {
          animation.currentTime = delay + fraction * duration;
          const sampled = getComputedStyle(element, pseudo);
          const top = Number.parseFloat(sampled.top);
          const width = Number.parseFloat(sampled.width);
          const height = Number.parseFloat(sampled.height);
          const [originXValue = "", originYValue = ""] = sampled.transformOrigin.split(" ");
          const originX = Number.parseFloat(originXValue);
          const originY = Number.parseFloat(originYValue);
          if (!Number.isFinite(originX) || !Number.isFinite(originY)) {
            throw new Error(`Invalid transform origin ${sampled.transformOrigin}`);
          }
          const matrix =
            sampled.transform === "none"
              ? new DOMMatrixReadOnly()
              : new DOMMatrixReadOnly(sampled.transform);
          const corners = [
            { x: 0, y: 0 },
            { x: width, y: 0 },
            { x: width, y: height },
            { x: 0, y: height },
          ];
          const points = corners.map((corner) =>
            new DOMPoint(corner.x - originX, corner.y - originY).matrixTransform(matrix),
          );
          const ys = points.map((point) => point.y + top + originY);
          return { top: Math.min(...ys), bottom: Math.max(...ys) };
        });
      });
      return {
        display: style.display,
        position: style.position,
        top: style.top,
        height: style.height,
        zIndex: style.zIndex,
        pointerEvents: style.pointerEvents,
        opacity: Number(style.opacity),
        opacityCeiling: opacities.length === 0 ? null : Math.max(...opacities),
        duration: Number.parseFloat(style.animationDuration),
        delay: Number.parseFloat(style.animationDelay),
        petals: style.backgroundImage.match(/radial-gradient\(/g)?.length ?? 0,
        properties,
        bounds,
      };
    });
  }, PETAL_LAYERS);
}

async function petalPreferences(page: Page) {
  return page.evaluate(() => ({
    wide: matchMedia("(width >= 56rem)").matches,
    fine: matchMedia("(pointer: fine)").matches,
    coarse: matchMedia("(pointer: coarse)").matches,
    transparency: matchMedia("(prefers-reduced-transparency: no-preference)").matches,
    reducedTransparency: matchMedia("(prefers-reduced-transparency: reduce)").matches,
    motion: matchMedia("(prefers-reduced-motion: no-preference)").matches,
    reducedMotion: matchMedia("(prefers-reduced-motion: reduce)").matches,
  }));
}

async function expectPetalsHidden(page: Page) {
  const displays = await page.evaluate(
    (layers) =>
      layers.map(({ selector, pseudo }) => {
        const element = document.querySelector(selector);
        if (element === null) throw new Error(`Missing ${selector}`);
        return getComputedStyle(element, pseudo).display;
      }),
    PETAL_LAYERS,
  );
  expect(displays).toEqual(["none", "none", "none"]);
}

async function emulatePetalMedia(
  page: Page,
  {
    coarse = false,
    reducedMotion = "no-preference",
    reducedTransparency = "no-preference",
  }: {
    coarse?: boolean;
    reducedMotion?: "reduce" | "no-preference";
    reducedTransparency?: "reduce" | "no-preference";
  } = {},
) {
  const session = await page.context().newCDPSession(page);
  await session.send("Emulation.setTouchEmulationEnabled", {
    enabled: coarse,
    maxTouchPoints: 1,
  });
  await session.send("Emulation.setEmulatedMedia", {
    features: [
      { name: "prefers-reduced-transparency", value: reducedTransparency },
      { name: "prefers-reduced-motion", value: reducedMotion },
    ],
  });
  return session;
}

async function openSakuraRoute(page: Page, route: { path: string; ready: RegExp }) {
  await page.goto(route.path);
  await expect(page.locator("main")).toContainText(route.ready);
  await expect(page.locator("html")).toHaveAttribute("data-theme", "sakura");
  await page.evaluate(() => document.fonts.ready.then(() => undefined));
}

async function openLocalizedSakuraRoute(
  page: Page,
  route: { path: string; ready: RegExp },
  locale: string,
) {
  await page.addInitScript((language) => {
    localStorage.setItem("replay-studio-locale", language);
  }, locale);
  await openSakuraRoute(page, route);
  await expect(page.locator("html")).toHaveAttribute("lang", locale);
}

async function fontOf(page: Page, selector: string) {
  return page
    .locator(selector)
    .first()
    .evaluate((element) => {
      const style = getComputedStyle(element);
      return {
        family: style.fontFamily,
        weight: style.fontWeight,
        text: element.textContent,
        textTransform: style.textTransform,
        letterSpacing: style.letterSpacing,
      };
    });
}

async function expectNoHorizontalOverflow(page: Page) {
  const widths = await page.evaluate(() => ({
    viewport: window.innerWidth,
    page: document.documentElement.scrollWidth,
  }));
  expect(widths.page).toBeLessThanOrEqual(widths.viewport);
}

async function holdVideo(page: Page) {
  let release: () => void = () => undefined;
  const pending = new Promise<void>((resolve) => {
    release = () => {
      resolve();
    };
  });
  await page.route("**/api/v1/media/*/content", async (route) => {
    await pending;
    await route.fallback();
  });
  return release;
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

for (const { locale } of PHONE_LOCALES) {
  test(`sakura scripts the brand and page heading without phone overflow (${locale})`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await mockApi(page, undefined, ["dow4"], {}, "sakura");
    await openLocalizedSakuraRoute(page, { path: "/?game=dow4", ready: /Tarsis Ultra/ }, locale);

    const brand = await fontOf(page, ".brand-name");
    const heading = await fontOf(page, ".page-head h1");
    expect(brand.family).toContain("Dancing Script Variable");
    expect(brand.weight).toBe("700");
    expect(brand.textTransform).toBe("none");
    expect(brand.letterSpacing).toBe("normal");
    expect(heading.family).toContain("Dancing Script Variable");
    expect(heading.weight).toBe("600");
    await expectNoHorizontalOverflow(page);
  });
}

for (const { locale, login } of PHONE_LOCALES) {
  test(`sakura scripts the auth heading without phone overflow (${locale})`, async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await mockApi(page, { state: "logged_out" }, ["dow4"], {}, "sakura");
    await openLocalizedSakuraRoute(page, { path: "/login", ready: login }, locale);

    const heading = await fontOf(page, ".auth-head h1");
    expect(heading.family).toContain("Dancing Script Variable");
    expect(heading.weight).toBe("600");
    await expectNoHorizontalOverflow(page);
  });
}

for (const { locale, setup } of PHONE_LOCALES) {
  test(`sakura scripts the setup heading without phone overflow (${locale})`, async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.addInitScript(() => {
      Object.assign(window, { __TAURI_INTERNALS__: {} });
    });
    await mockApi(page, undefined, ["dow4"], {}, "sakura");
    await page.route("**/desktop/state", (route) =>
      route.fulfill({
        contentType: "application/json",
        body: JSON.stringify(DESKTOP_SETUP),
      }),
    );
    await page.route("**/desktop/language", (route) => route.fulfill({ status: 204 }));
    await openLocalizedSakuraRoute(page, { path: "/setup", ready: setup }, locale);

    const heading = await fontOf(page, ".setup-head h1");
    expect(heading.family).toContain("Dancing Script Variable");
    expect(heading.weight).toBe("600");
    await expectNoHorizontalOverflow(page);
  });
}

test("sakura keeps display fonts on maps, panels, and state titles", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await mockApi(page, undefined, ["dow4"], {}, "sakura");
  await openSakuraRoute(page, { path: "/account/games", ready: /World of Warcraft/ });
  const panels = await page.locator(".card h2").evaluateAll((elements) =>
    elements.map((element) => {
      const style = getComputedStyle(element);
      return { family: style.fontFamily, weight: style.fontWeight };
    }),
  );
  expect(panels.length).toBeGreaterThan(0);
  for (const panel of panels) {
    expect(panel.family).toContain("Quicksand Variable");
    expect(panel.family).not.toContain("Dancing Script Variable");
    expect(panel.weight).toBe("700");
  }
  await expectNoHorizontalOverflow(page);

  await openSakuraRoute(page, {
    path: "/matches/dow4/S1",
    ready: /Overextended on the relic/,
  });
  const map = await fontOf(page, ".scoreboard-map");
  expect(map.text).toBe("HIGHLANDS_PRISMSITE_DOMINATION_3V3");
  expect(map.family).toContain("Quicksand Variable");
  expect(map.family).not.toContain("Dancing Script Variable");
  expect(map.weight).toBe("700");
  await expectNoHorizontalOverflow(page);

  await openSakuraRoute(page, { path: "/nowhere", ready: /Page not found/ });
  const state = await fontOf(page, ".state-title");
  expect(state.family).toContain("Quicksand Variable");
  expect(state.family).not.toContain("Dancing Script Variable");
  expect(state.weight).toBe("700");
  await expectNoHorizontalOverflow(page);
});

test.describe("sakura petals", () => {
  test.beforeEach(async ({ page }, testInfo) => {
    test.skip(testInfo.project.name !== "desktop", "Requires Chromium media emulation");
    await page.setViewportSize({ width: 1440, height: 900 });
    await mockApi(page, undefined, ["dow4"], {}, "sakura");
  });

  test("activates six petals with only transform and opacity motion", async ({ page }) => {
    const media = await emulatePetalMedia(page);
    await openSakuraRoute(page, { path: "/?game=dow4", ready: /Tarsis Ultra/ });
    expect(await petalPreferences(page)).toEqual(PETAL_MEDIA_ALLOWED);

    const styles = await petalStyles(page);
    expect(styles.map((style) => style.display)).toEqual(["block", "block", "block"]);
    expect(styles.map((style) => style.properties)).toEqual([
      ["opacity"],
      ["opacity", "transform"],
      ["opacity", "transform"],
    ]);
    expect(styles.map((style) => style.petals)).toEqual([2, 2, 2]);
    expect(styles.map((style) => style.top)).toEqual(["56px", "72px", "72px"]);
    expect(styles.map((style) => style.height)).toEqual(["176px", "64px", "64px"]);
    const topbarBottom = await page
      .locator(".topbar")
      .evaluate((element) => element.getBoundingClientRect().bottom + window.scrollY);
    const bounds = styles.flatMap((style) => style.bounds);
    expect(bounds).toHaveLength(15);
    for (const bound of bounds) {
      expect(bound.top).toBeGreaterThanOrEqual(topbarBottom - 0.01);
      expect(bound.bottom).toBeLessThanOrEqual(topbarBottom + 176.01);
    }
    expect(new Set(styles.map((style) => style.duration)).size).toBe(3);
    for (const style of styles) {
      expect(style.position).toBe("absolute");
      expect(style.zIndex).toBe("1");
      expect(style.pointerEvents).toBe("none");
      expect(style.opacity).toBeLessThanOrEqual(0.35);
      expect(style.opacityCeiling).toBe(0.35);
      expect(style.duration).toBeGreaterThanOrEqual(15);
      expect(style.duration).toBeLessThanOrEqual(23);
      expect(style.delay).toBeLessThan(0);
    }
    await media.detach();
  });

  test("hides the petals at 390 px with every other preference allowing them", async ({ page }) => {
    const media = await emulatePetalMedia(page);
    await page.setViewportSize({ width: 390, height: 844 });
    await openSakuraRoute(page, { path: "/?game=dow4", ready: /Tarsis Ultra/ });
    expect(await petalPreferences(page)).toEqual({ ...PETAL_MEDIA_ALLOWED, wide: false });
    await expectPetalsHidden(page);
    await expectNoHorizontalOverflow(page);
    await media.detach();
  });

  test("hides the petals for a coarse pointer on a desktop viewport", async ({ page }) => {
    const media = await emulatePetalMedia(page, { coarse: true });
    await openSakuraRoute(page, { path: "/?game=dow4", ready: /Tarsis Ultra/ });
    expect(await petalPreferences(page)).toEqual({
      ...PETAL_MEDIA_ALLOWED,
      fine: false,
      coarse: true,
    });
    await expectPetalsHidden(page);
    await media.detach();
  });

  test("hides the petals under reduced motion", async ({ page }) => {
    const media = await emulatePetalMedia(page, { reducedMotion: "reduce" });
    await openSakuraRoute(page, { path: "/?game=dow4", ready: /Tarsis Ultra/ });
    expect(await petalPreferences(page)).toEqual({
      ...PETAL_MEDIA_ALLOWED,
      motion: false,
      reducedMotion: true,
    });
    await expectPetalsHidden(page);
    await media.detach();
  });

  test("hides the petals under reduced transparency", async ({ page }) => {
    const media = await emulatePetalMedia(page, { reducedTransparency: "reduce" });
    await openSakuraRoute(page, { path: "/?game=dow4", ready: /Tarsis Ultra/ });
    expect(await petalPreferences(page)).toEqual({
      ...PETAL_MEDIA_ALLOWED,
      transparency: false,
      reducedTransparency: true,
    });
    await expectPetalsHidden(page);
    await media.detach();
  });

  test("hides the petals on the match route with a player and video", async ({ page }) => {
    const media = await emulatePetalMedia(page);
    const releaseVideo = await holdVideo(page);
    try {
      await page.goto("/matches/dow4/S1", { waitUntil: "domcontentloaded" });
      await expect(page.locator("main")).toContainText(/Overextended on the relic/);
      await expect(page.locator("html")).toHaveAttribute("data-theme", "sakura");
      await expect(page.locator(".player-stage")).toHaveCount(1);
      await expect(page.locator(".player-stage video")).toHaveCount(1);
      expect(await petalPreferences(page)).toEqual(PETAL_MEDIA_ALLOWED);
      await expectPetalsHidden(page);
    } finally {
      releaseVideo();
      await media.detach();
    }
  });
});
