/// <reference types="node" />
import { expect, test, type Page } from "@playwright/test";
import type { AuthState } from "../src/api/generated/AuthState";
import type { Game } from "../src/api/generated/Game";
import { mockApi } from "./mock";

interface Screen {
  name: string;
  path: string;
  auth?: AuthState;
  /** The games the server shows. One by default, so the header has no game switcher. */
  games?: readonly Game[];
  /** Text that shows once the screen has its data, so the checks never run on a skeleton. */
  ready: RegExp;
}

const SCREENS: Screen[] = [
  {
    name: "login",
    path: "/login",
    auth: { state: "logged_out" },
    ready: /taurine|password|passe/i,
  },
  { name: "setup", path: "/setup", auth: { state: "setup_required" }, ready: /password|passe/i },
  { name: "list", path: "/", ready: /Tarsis Ultra/ },
  { name: "match", path: "/matches/dow4/S1", ready: /Overextended on the relic/ },
  {
    name: "list-two-games",
    path: "/?game=dow4",
    games: ["dow4", "wow"],
    ready: /Tarsis Ultra/,
  },
  {
    name: "list-wow",
    path: "/?game=wow",
    games: ["dow4", "wow"],
    ready: /Blinding Vale|val Aveuglant/,
  },
  {
    name: "key",
    path: "/matches/wow/2026-08-19T20%3A00%3A50-584?game=wow",
    games: ["dow4", "wow"],
    ready: /Blinding Vale|val Aveuglant/,
  },
  {
    name: "list-lol",
    path: "/?game=lol",
    games: ["dow4", "wow", "lol"],
    ready: /Summoner's Rift|Faille de l’invocateur/,
  },
  {
    name: "match-lol",
    path: "/matches/lol/lol-20261224T170000-kayn?game=lol",
    games: ["dow4", "wow", "lol"],
    ready: /Eclipse/,
  },
  {
    name: "match-two-games",
    path: "/matches/dow4/S1",
    games: ["dow4", "wow"],
    ready: /Overextended on the relic/,
  },
  { name: "media", path: "/media", ready: /PC de Taurine/ },
  { name: "storage", path: "/media?tab=storage", ready: /7/ },
  { name: "ai", path: "/ai", ready: /MCP/ },
  { name: "password", path: "/account/password", ready: /password|passe/i },
  { name: "devices", path: "/account/devices", ready: /PC de Taurine/ },
  { name: "games", path: "/account/games", ready: /World of Warcraft/ },
  { name: "not-found", path: "/nowhere", ready: /./ },
];

const LANGUAGES = ["en", "fr"] as const;

/** WCAG 2.5.5: a target the finger hits is at least 44 by 44 CSS pixels. */
const TOUCH_TARGET = 44;

async function open(page: Page, screen: Screen, language: string) {
  await page.addInitScript((lang) => {
    localStorage.setItem("replay-studio-locale", lang);
  }, language);
  await mockApi(page, screen.auth, screen.games);
  await page.goto(screen.path);
  await expect(page.locator("main")).toContainText(screen.ready);
  await expect(page.locator("[aria-busy=true]")).toHaveCount(0);
}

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

/** Controls smaller than a fingertip. Inline links are exempt, as WCAG allows for links in text. */
function smallTargets(min: number): string[] {
  const selector =
    "a[href], button, input:not([type=hidden]), select, textarea, summary, [role=tab], [role=menuitem], [tabindex='0']";
  const found: string[] = [];
  for (const el of document.querySelectorAll<HTMLElement>(selector)) {
    const box = el.getBoundingClientRect();
    if (box.width === 0) continue;
    if (el.tagName === "A" && getComputedStyle(el).display === "inline") continue;
    // WCAG 2.5.8 equivalent: an ancestor does the same thing with a target large enough.
    if (el.closest("[data-touch-equivalent]")) continue;
    const label = el.closest("label");
    const target = label ? label.getBoundingClientRect() : box;
    if (target.height < min - 0.5 || target.width < min - 0.5) {
      const name = (el.getAttribute("aria-label") ?? el.textContent).trim().slice(0, 30);
      found.push(
        `${el.tagName.toLowerCase()} "${name}" ${String(Math.round(target.width))}x${String(Math.round(target.height))}`,
      );
    }
  }
  return found;
}

/** Safari's bars already take part of the height: bars of the page may take at most this share. */
const MAX_PINNED_SHARE = 0.25;

/**
 * Bars the page pins to an edge and the share of the visible height they hide. A bar is what stays
 * put while the page scrolls under it; a sticky element with no room to stick scrolls away.
 */
async function pinnedBars(): Promise<{ bars: string[]; share: number }> {
  const frame = () => new Promise((resolve) => requestAnimationFrame(resolve));
  const candidates = [...document.body.querySelectorAll<HTMLElement>("*")].filter((el) => {
    const { position } = getComputedStyle(el);
    const box = el.getBoundingClientRect();
    return (
      (position === "fixed" || position === "sticky") &&
      box.height > 0 &&
      box.width >= innerWidth / 2
    );
  });
  const step = Math.min(
    innerHeight / 2,
    document.documentElement.scrollHeight - innerHeight - scrollY,
  );
  const before = candidates.map((el) => el.getBoundingClientRect().top);
  scrollBy(0, step);
  await frame();
  const bars: string[] = [];
  let covered = 0;
  candidates.forEach((el, i) => {
    const box = el.getBoundingClientRect();
    if (step > 0 && Math.abs(box.top - (before[i] ?? 0)) > 1) return;
    bars.push(
      `${el.tagName.toLowerCase()}.${[...el.classList].join(".")} ${String(Math.round(box.height))}px`,
    );
    covered += Math.min(box.height, innerHeight);
  });
  scrollTo(0, 0);
  return { bars, share: covered / innerHeight };
}

/**
 * Pairs of text that draw over each other. Each line box counts on its own, so text that wraps
 * around its neighbour on the next line is not an overlap. A closed disclosure draws nothing.
 */
function overlappingText(): string[] {
  const hasText = (el: Element) =>
    [...el.childNodes].some(
      (n) => n.nodeType === Node.TEXT_NODE && (n.textContent ?? "").trim() !== "",
    );
  const texts = [...document.body.querySelectorAll<HTMLElement>("*")].flatMap((el) => {
    const style = getComputedStyle(el);
    if (!hasText(el) || style.visibility === "hidden" || style.opacity === "0") return [];
    if (el.closest("details:not([open]) > :not(summary)")) return [];
    const lines = [...el.getClientRects()].filter((r) => r.width > 1 && r.height > 1);
    return lines.length === 0 ? [] : [{ el, lines }];
  });
  const name = (el: Element) => el.textContent.trim().slice(0, 20);
  const found: string[] = [];
  texts.forEach((a, i) => {
    for (const b of texts.slice(i + 1)) {
      if (a.el.contains(b.el) || b.el.contains(a.el)) continue;
      const hit = a.lines.some((r) =>
        b.lines.some(
          (s) =>
            Math.min(r.right, s.right) - Math.max(r.left, s.left) > 2 &&
            Math.min(r.bottom, s.bottom) - Math.max(r.top, s.top) > 2,
        ),
      );
      if (hit) found.push(`"${name(a.el)}" over "${name(b.el)}"`);
    }
  });
  return found;
}

/** A label or a hint said twice on one screen: two fields that look like one, or a hint that adds nothing. */
function repeatedFieldText(): string[] {
  const seen = new Map<string, number>();
  for (const el of document.querySelectorAll(".field-label, .field-hint, legend")) {
    const text = el.textContent.trim().toLowerCase();
    if (text !== "") seen.set(text, (seen.get(text) ?? 0) + 1);
  }
  return [...seen].filter(([, n]) => n > 1).map(([text, n]) => `"${text}" x${String(n)}`);
}

/** Fields side by side whose boxes do not line up: same row, different top or height. */
function misalignedFields(): string[] {
  const rows = new Map<number, DOMRect[]>();
  for (const field of document.querySelectorAll(".field")) {
    const control = field.querySelector(".input, .select");
    if (control === null) continue;
    const top = Math.round(field.getBoundingClientRect().top);
    rows.set(top, [...(rows.get(top) ?? []), control.getBoundingClientRect()]);
  }
  return [...rows].flatMap(([top, boxes]) => {
    const tops = new Set(boxes.map((b) => Math.round(b.top)));
    const heights = new Set(boxes.map((b) => Math.round(b.height)));
    return tops.size > 1 || heights.size > 1
      ? [`row at ${String(top)}: tops ${[...tops].join("/")}, heights ${[...heights].join("/")}`]
      : [];
  });
}

/** One place, one name: the top bar's link to this page says what the page's title says. */
function navNameMismatch(): string[] {
  const here = document.querySelector<HTMLAnchorElement>('nav a[aria-current="page"]');
  const title = document.querySelector("main h1");
  if (here === null || title === null) return [];
  const link = here.textContent.trim().toLowerCase();
  const heading = title.textContent.trim().toLowerCase();
  return link === heading ? [] : [`nav "${link}" for page "${heading}"`];
}

/**
 * Two visible controls with one name on one screen are two ways to do one thing. Rows of a list
 * repeat their own controls, so a control inside a list item or a table row is compared within it.
 */
function duplicateControls(): string[] {
  const seen = new Map<string, number>();
  const count = (key: string) => seen.set(key, (seen.get(key) ?? 0) + 1);
  for (const el of document.querySelectorAll<HTMLElement>("a[href], button, [role=tab]")) {
    if (el.getBoundingClientRect().width === 0 || el.closest("li, tr, [role=tablist]")) continue;
    const name = (el.getAttribute("aria-label") ?? el.textContent).trim().toLowerCase();
    if (name !== "") count(`name "${name}"`);
    // The top bar is the map of the app; the page itself links to a place once.
    const href = el.getAttribute("href");
    if (href !== null && el.closest("main")) count(`link to ${href}`);
  }
  return [...seen].filter(([, n]) => n > 1).map(([key, n]) => `${key} x${String(n)}`);
}

for (const language of LANGUAGES) {
  for (const screen of SCREENS) {
    test(`${language} ${screen.name} fits the screen`, async ({ page }, info) => {
      await open(page, screen, language);
      if (process.env.CAPTURE) {
        await page.screenshot({
          path: `e2e/screens/${info.project.name}-${language}-${screen.name}.png`,
          fullPage: true,
        });
      }
      expect(await page.evaluate(overflowing)).toEqual([]);
      expect(await page.evaluate(duplicateControls)).toEqual([]);
      expect(await page.evaluate(overlappingText)).toEqual([]);
      expect(await page.evaluate(repeatedFieldText)).toEqual([]);
      expect(await page.evaluate(misalignedFields)).toEqual([]);
      expect(await page.evaluate(navNameMismatch)).toEqual([]);
      const pinned = await page.evaluate(pinnedBars);
      expect(pinned.share, pinned.bars.join(", ")).toBeLessThanOrEqual(MAX_PINNED_SHARE);
      if (info.project.use.hasTouch) {
        expect(await page.evaluate(smallTargets, TOUCH_TARGET)).toEqual([]);
      }
    });
  }
}

test("each check reports the defect it names", async ({ page }, info) => {
  test.skip(info.project.name !== "iphone-18-pro");
  await page.setContent(`
    <meta name="viewport" content="width=device-width">
    <nav><a href="/" aria-current="page">Home</a></nav>
    <main>
      <h1>Matches</h1>
      <div style="width: 500px">wide</div>
      <button style="width: 20px; height: 20px">x</button>
      <a href="/a" style="display: block">Same</a>
      <button>same</button>
      <a href="/a" style="display: block">Other</a>
      <p style="margin-top: -1.5em">over the link</p>
      <div style="height: 2000px"></div>
      <nav class="banner" style="position: fixed; bottom: 0; width: 100%; height: 200px"></nav>
      <p class="field-hint">Days after the upload.</p>
      <p class="field-hint">Days after the upload.</p>
      <div style="display: flex">
        <div class="field"><input class="input" style="height: 38px" /></div>
        <div class="field"><input class="input" style="height: 48px" /></div>
      </div>
    </main>`);
  expect(await page.evaluate(overflowing)).toContain("div spans 8..508");
  expect(await page.evaluate(smallTargets, TOUCH_TARGET)).toContain('button "x" 20x20');
  expect(await page.evaluate(duplicateControls)).toEqual(['name "same" x2', "link to /a x2"]);
  expect((await page.evaluate(misalignedFields)).length).toBe(1);
  expect(await page.evaluate(navNameMismatch)).toEqual(['nav "home" for page "matches"']);
  expect(await page.evaluate(repeatedFieldText)).toEqual(['"days after the upload." x2']);
  expect(await page.evaluate(overlappingText)).toContain('"Other" over "over the link"');
  const pinned = await page.evaluate(pinnedBars);
  expect(pinned.bars).toEqual(["nav.banner 200px"]);
  expect(pinned.share).toBeGreaterThan(MAX_PINNED_SHARE);
});
