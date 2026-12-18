/// <reference types="node" />
import { expect, test, type Page } from "@playwright/test";
import type { AuthState } from "../src/api/generated/AuthState";
import { mockApi } from "./mock";

interface Screen {
  name: string;
  path: string;
  auth?: AuthState;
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
  { name: "media", path: "/media", ready: /PC de Taurine/ },
  { name: "storage", path: "/media?tab=storage", ready: /7/ },
  { name: "password", path: "/account/password", ready: /password|passe/i },
  { name: "devices", path: "/account/devices", ready: /PC de Taurine/ },
  { name: "not-found", path: "/nowhere", ready: /./ },
];

const LANGUAGES = ["en", "fr"] as const;

/** WCAG 2.5.5: a target the finger hits is at least 44 by 44 CSS pixels. */
const TOUCH_TARGET = 44;

async function open(page: Page, screen: Screen, language: string) {
  await page.addInitScript((lang) => {
    localStorage.setItem("replay-studio-locale", lang);
  }, language);
  await mockApi(page, screen.auth);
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
    <main>
      <div style="width: 500px">wide</div>
      <button style="width: 20px; height: 20px">x</button>
      <a href="/a" style="display: block">Same</a>
      <button>same</button>
      <a href="/a" style="display: block">Other</a>
    </main>`);
  expect(await page.evaluate(overflowing)).toContain("div spans 8..508");
  expect(await page.evaluate(smallTargets, TOUCH_TARGET)).toContain('button "x" 20x20');
  expect(await page.evaluate(duplicateControls)).toEqual(['name "same" x2', "link to /a x2"]);
});
