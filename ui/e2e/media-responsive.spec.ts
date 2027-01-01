/// <reference types="node" />
import { expect, test, type Page } from "@playwright/test";
import type { DesktopState } from "../src/api/generated/DesktopState";
import { mockApi } from "./mock";

interface Route {
  name: string;
  path: string;
  ready: string;
  content: string;
  client: "browser" | "desktop";
}

interface Report {
  overflowing: string[];
  bottomOverlaps: string[];
}

const DESKTOP = {
  settings: {
    mode: { kind: "remote", url: "http://homeserver:17420" },
    gallery: "D:\\Clips",
    games: { dow4: "C:\\Player.log" },
    launch_at_login: true,
    recording: true,
  },
  settings_error: null,
  token: "credential_store",
  detected: { gallery: null, logs: { dow4: { path: null, exists: false } } },
  error: null,
  failures: [],
  version: "0.3.0",
  pickup_miss: null,
  suggestions: [],
} satisfies DesktopState;

const MEDIA = {
  name: "media",
  path: "/media",
  ready: "PC de Taurine",
  content: ".media-item:last-child",
  client: "browser",
} satisfies Route;

const MEDIA_REMOTE = {
  ...MEDIA,
  name: "media remote desktop",
  client: "desktop",
} satisfies Route;

const ROUTES = [
  {
    name: "match list",
    path: "/",
    ready: "Tarsis Ultra",
    content: ".match-row:last-child",
    client: "browser",
  },
  {
    name: "match",
    path: "/matches/dow4/S3",
    ready: "HIGHLANDS_PRISMSITE_DOMINATION_3V3",
    content: ".match > :last-child",
    client: "browser",
  },
  MEDIA,
  MEDIA_REMOTE,
  {
    name: "settings remote desktop",
    path: "/settings",
    ready: "Réglages",
    content: ".settings .step:last-of-type",
    client: "desktop",
  },
] satisfies Route[];

const VIEWPORTS = [
  { width: 390, height: 844, project: "iphone-18-pro" },
  { width: 1440, height: 900, project: "desktop" },
] as const;

function readCapturePhase(): "before" | "after" | null {
  const value = process.env.CAPTURE_PHASE;
  if (value === undefined || value === "") return null;
  if (value !== "before" && value !== "after") {
    throw new Error(
      `CAPTURE_PHASE must be "before", "after", or empty; received ${JSON.stringify(value)}`,
    );
  }
  return value;
}

const CAPTURE_PHASE = readCapturePhase();

/** Elements that stick out of the viewport sideways, unless a scroll container of theirs clips them. */
function overflowing(): string[] {
  const width = document.documentElement.clientWidth;
  const describe = (el: Element) =>
    `${el.tagName.toLowerCase()}${el.id ? `#${el.id}` : ""}${[...el.classList].map((c) => `.${c}`).join("")}`;
  const clipped = (el: Element) => {
    for (let at = el.parentElement; at && at !== document.body; at = at.parentElement) {
      if (/auto|scroll|hidden|clip/.test(getComputedStyle(at).overflowX)) return true;
    }
    return false;
  };
  const found: string[] = [];
  if (document.documentElement.scrollWidth > width) {
    found.push(
      `page is ${String(document.documentElement.scrollWidth)} px wide for ${String(width)}`,
    );
  }
  for (const el of document.body.querySelectorAll("*")) {
    const box = el.getBoundingClientRect();
    if (box.width === 0 || getComputedStyle(el).visibility === "hidden") continue;
    if ((box.right > width + 1 || box.left < -1) && !clipped(el)) {
      found.push(
        `${describe(el)} spans ${String(Math.round(box.left))}..${String(Math.round(box.right))}`,
      );
    }
  }
  return found;
}

function bottomOverlaps(content: string): string[] {
  const describe = (el: Element) =>
    `${el.tagName.toLowerCase()}${el.id ? `#${el.id}` : ""}${[...el.classList].map((c) => `.${c}`).join("")}`;
  const target = document.querySelector(content);
  if (target === null) return [`missing ${content}`];
  const box = target.getBoundingClientRect();
  const found: string[] = [];
  for (const el of document.body.querySelectorAll("*")) {
    const style = getComputedStyle(el);
    if (style.position !== "fixed" && style.position !== "sticky") continue;
    if (style.visibility === "hidden" || style.opacity === "0") continue;
    const bar = el.getBoundingClientRect();
    const atBottom = style.bottom !== "auto";
    if (!atBottom || bar.width === 0 || bar.height === 0 || bar.top >= innerHeight) continue;
    const horizontal = Math.min(box.right, bar.right) - Math.max(box.left, bar.left);
    const vertical = Math.min(box.bottom, bar.bottom) - Math.max(box.top, bar.top);
    if (horizontal > 1 && vertical > 1) {
      found.push(
        `${describe(el)} overlaps ${describe(target)} by ${String(Math.round(vertical))}px vertically`,
      );
    }
  }
  return found;
}

function nextFrame(): Promise<number> {
  return new Promise((resolve) => requestAnimationFrame(resolve));
}

async function open(page: Page, route: Route): Promise<void> {
  await page.addInitScript(() => {
    localStorage.setItem("replay-studio-locale", "fr");
  });
  if (route.client === "desktop") {
    await page.addInitScript(() => {
      Object.assign(window, { __TAURI_INTERNALS__: {} });
    });
  }
  await mockApi(page);
  if (route.client === "desktop") {
    await page.route(
      (url) => url.pathname.startsWith("/desktop/"),
      (desktopRoute) => {
        const request = desktopRoute.request();
        const path = new URL(request.url()).pathname;
        if (path === "/desktop/state" && request.method() === "GET") {
          return desktopRoute.fulfill({ json: DESKTOP });
        }
        if (path === "/desktop/language" && request.method() === "PUT") {
          return desktopRoute.fulfill({
            contentType: "application/json",
            body: request.postData() ?? "null",
          });
        }
        return desktopRoute.fulfill({ status: 204 });
      },
    );
  }
  await page.goto(route.path);
  await expect(page.locator("main")).toContainText(route.ready);
  await expect(page.locator(route.content).last()).toBeVisible();
  await expect(page.locator("[aria-busy=true]")).toHaveCount(0);
}

async function scroll(page: Page, where: "top" | "bottom"): Promise<void> {
  await page.evaluate((destination) => {
    scrollTo(0, destination === "bottom" ? document.documentElement.scrollHeight : 0);
  }, where);
  await page.evaluate(nextFrame);
}

async function measure(page: Page, name: string, content: string): Promise<Report> {
  const report = {
    overflowing: await page.evaluate(overflowing),
    bottomOverlaps: await page.evaluate(bottomOverlaps, content),
  };
  if (CAPTURE_PHASE !== null) {
    console.log(JSON.stringify({ phase: CAPTURE_PHASE, name, ...report }));
  }
  return report;
}

async function capture(page: Page, name: string, fullPage: boolean): Promise<void> {
  if (CAPTURE_PHASE === null) return;
  await page.screenshot({
    path: `../docs/design/mobile-media-overflow/${CAPTURE_PHASE}-${name}.png`,
    fullPage,
  });
}

test("remote media receptions fit 390x844 at 100, 105 and 110 percent root text", async ({
  page,
}, info) => {
  test.skip(info.project.name !== "iphone-18-pro", "Use the iPhone WebKit project at 390x844");
  await page.setViewportSize({ width: 390, height: 844 });
  await open(page, MEDIA_REMOTE);
  await expect(page.locator(".media-item")).toHaveCount(1);

  await scroll(page, "top");
  const initial = await measure(page, "390", MEDIA.content);
  await capture(page, "390", true);

  await scroll(page, "bottom");
  const bottom = await measure(page, "390-bottom", MEDIA.content);
  await capture(page, "390-bottom", false);

  const scaled: { scale: number; report: Report }[] = [];
  for (const scale of [100, 105, 110]) {
    await page.evaluate((percentage) => {
      document.documentElement.style.fontSize = `${String(percentage)}%`;
    }, scale);
    await scroll(page, "top");
    const name = `390-text-${String(scale)}`;
    const report = await measure(page, name, MEDIA.content);
    await capture(page, name, false);
    scaled.push({ scale, report });
  }

  expect(
    initial.overflowing,
    `Media horizontal overflow at 390x844: ${initial.overflowing.join("; ")}`,
  ).toEqual([]);
  expect(
    bottom.bottomOverlaps,
    `Bottom bar overlaps media at 390x844: ${bottom.bottomOverlaps.join("; ")}`,
  ).toEqual([]);
  for (const { scale, report } of scaled) {
    expect(
      report.overflowing,
      `Media horizontal overflow at root text ${String(scale)}%: ${report.overflowing.join("; ")}`,
    ).toEqual([]);
    expect(
      report.bottomOverlaps,
      `Media bottom overlap at root text ${String(scale)}%: ${report.bottomOverlaps.join("; ")}`,
    ).toEqual([]);
  }

  const navigation = page.locator(".topbar-nav");
  const lastLink = navigation.locator("a").last();
  await lastLink.scrollIntoViewIfNeeded();
  await expect(lastLink).toBeInViewport({ ratio: 0.99 });
  expect(
    await page.evaluate(overflowing),
    "Scrolling the navigation rail must not widen the page",
  ).toEqual([]);
});

for (const route of ROUTES) {
  for (const viewport of VIEWPORTS) {
    const size = `${String(viewport.width)}x${String(viewport.height)}`;
    test(`${route.name} fits ${size}`, async ({ page }, info) => {
      test.skip(info.project.name !== viewport.project, `Use ${viewport.project} for ${size}`);
      await page.setViewportSize({ width: viewport.width, height: viewport.height });
      await open(page, route);
      await scroll(page, "bottom");
      const report = await measure(page, `${String(viewport.width)}-${route.name}`, route.content);
      expect(
        report.overflowing,
        `${route.name} horizontal overflow at ${size}: ${report.overflowing.join("; ")}`,
      ).toEqual([]);
      expect(
        report.bottomOverlaps,
        `${route.name} bottom overlap at ${size}: ${report.bottomOverlaps.join("; ")}`,
      ).toEqual([]);
    });
  }
}

test("remote navigation keeps the focus ring inside its rail at 390x844", async ({
  page,
}, info) => {
  test.skip(info.project.name !== "iphone-18-pro", "Use the iPhone WebKit project at 390x844");
  await page.setViewportSize({ width: 390, height: 844 });
  for (const percentage of [100, 110]) {
    await open(page, MEDIA_REMOTE);
    await page.evaluate((value) => {
      document.documentElement.style.fontSize = `${String(value)}%`;
    }, percentage);
    await page.locator(".brand").focus();

    const links = page.locator(".topbar-nav a");
    for (let index = 0; index < (await links.count()); index += 1) {
      const link = links.nth(index);
      const name = String(await link.textContent());
      await page.keyboard.press("Tab");
      await expect(link).toBeFocused();
      expect(await link.evaluate((el) => el.matches(":focus-visible")), name).toBe(true);
      await expect
        .poll(
          () =>
            link.evaluate((el) => {
              const rail = el.parentElement;
              if (rail === null) throw new Error("Navigation link has no rail");
              const style = getComputedStyle(el);
              const outset =
                Number.parseFloat(style.outlineOffset) + Number.parseFloat(style.outlineWidth);
              const box = el.getBoundingClientRect();
              const railBox = rail.getBoundingClientRect();
              return Math.max(
                railBox.left - (box.left - outset),
                railBox.top - (box.top - outset),
                box.right + outset - railBox.right,
                box.bottom + outset - railBox.bottom,
              );
            }),
          { message: `${name} at ${String(percentage)}% focus ring stays clipped` },
        )
        .toBeLessThanOrEqual(0.1);
    }
  }
});

test("remote pointer activates a partially visible navigation link", async ({ page }, info) => {
  test.skip(
    info.project.name !== "iphone-18-pro" && info.project.name !== "desktop",
    "Use iPhone WebKit or desktop Chromium at 390x844",
  );
  await page.setViewportSize({ width: 390, height: 844 });
  await open(page, MEDIA_REMOTE);
  await page.evaluate(() => {
    document.documentElement.style.fontSize = "110%";
  });

  const target = await page.locator(".topbar-nav a").evaluateAll((links) => {
    for (const el of links) {
      if (!(el instanceof HTMLAnchorElement) || el.parentElement === null) continue;
      const box = el.getBoundingClientRect();
      const railBox = el.parentElement.getBoundingClientRect();
      if (box.left >= railBox.left && box.right <= railBox.right) continue;
      const left = Math.max(box.left, railBox.left);
      const right = Math.min(box.right, railBox.right);
      if (right - left >= 8) {
        return { href: el.href, x: left + 2, y: box.top + box.height / 2 };
      }
    }
    throw new Error("No partially visible navigation link");
  });
  if (info.project.name === "iphone-18-pro") {
    await page.touchscreen.tap(target.x, target.y);
  } else {
    await page.mouse.click(target.x, target.y);
  }
  await expect.poll(() => new URL(page.url()).pathname).toBe(new URL(target.href).pathname);
});

test("bottom overlap probe detects and clears a synthetic fixed nav", async ({ page }, info) => {
  test.skip(info.project.name !== "iphone-18-pro", "Use the iPhone WebKit project at 390x844");
  await page.setViewportSize({ width: 390, height: 844 });
  await page.setContent(`
    <meta name="viewport" content="width=device-width">
    <style>
      body { margin: 0; }
      .probe-content { height: 1000px; }
      #synthetic-bottom {
        position: fixed; bottom: 0; left: 0; width: 100%; height: 64px;
      }
    </style>
    <div class="probe-content">Synthetic probe content</div>
    <nav id="synthetic-bottom">Synthetic fixed bottom nav</nav>
  `);
  await scroll(page, "bottom");
  const withNav = await page.evaluate(bottomOverlaps, ".probe-content");
  expect(withNav.join("\n"), "The probe missed the synthetic fixed bottom nav").toContain(
    "nav#synthetic-bottom",
  );

  await page.locator("#synthetic-bottom").evaluate((nav) => {
    nav.remove();
  });
  const withoutNav = await page.evaluate(bottomOverlaps, ".probe-content");
  expect(withoutNav, "Removing the synthetic nav must clear the overlap").toEqual([]);
});
