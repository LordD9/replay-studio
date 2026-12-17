/// <reference types="node" />
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import ts from "typescript";
import { describe, expect, it } from "vitest";

const SRC = join(process.cwd(), "src");
const TOKENS = "theme/tokens.css";
const DICTIONARIES = ["i18n/en.tsx", "i18n/fr.tsx"];

function files(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    return entry.isDirectory() ? files(path) : [relative(SRC, path)];
  });
}

const ALL = files(SRC);
const isTest = (path: string) => /\.test\.tsx?$/.test(path) || path.startsWith("test/");
const isGenerated = (path: string) => path.startsWith("api/generated/");
const STYLESHEETS = ALL.filter((p) => p.endsWith(".css"));
const SOURCES = ALL.filter((p) => /\.tsx?$/.test(p) && !isTest(p) && !isGenerated(p));

const read = (path: string) => readFileSync(join(SRC, path), "utf8");
const withoutComments = (css: string) => css.replace(/\/\*[\s\S]*?\*\//g, "");

const COLOUR = /#[0-9a-f]{3,8}\b|\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch)\(/i;
const NAMED_COLOUR =
  /(?:^|[\s:,(])(?:white|black|red|green|blue|yellow|orange|purple|pink|gray|grey)(?=[\s;,)]|$)/;
const LENGTH = /(?<![\w-])\d*\.?\d+(?:px|rem|em|pt|cm|mm|in|ch|ex)\b/;

function sourceStrings(path: string): string[] {
  const source = ts.createSourceFile(path, read(path), ts.ScriptTarget.Latest, true);
  const found: string[] = [];
  const visit = (node: ts.Node) => {
    if (ts.isStringLiteralLike(node) || ts.isTemplateLiteralToken(node)) {
      found.push(node.text);
    }
    ts.forEachChild(node, visit);
  };
  visit(source);
  return found;
}

describe("design tokens", () => {
  it("are the only place with a literal colour or length", () => {
    const offending = [
      ...STYLESHEETS.filter((p) => p !== TOKENS).flatMap((path) =>
        withoutComments(read(path))
          .split("\n")
          .map((line, i) => ({ where: `${path}:${String(i + 1)}`, line }))
          .filter(({ line }) => COLOUR.test(line) || NAMED_COLOUR.test(line) || LENGTH.test(line))
          .map(({ where, line }) => `${where} ${line.trim()}`),
      ),
      ...SOURCES.flatMap((path) =>
        sourceStrings(path)
          .filter((text) => COLOUR.test(text) || LENGTH.test(text))
          .map((text) => `${path} "${text}"`),
      ),
    ];
    expect(offending).toEqual([]);
  });

  it("define every custom property the UI reads", () => {
    const css = STYLESHEETS.map((p) => withoutComments(read(p))).join("\n");
    const strings = SOURCES.flatMap(sourceStrings);
    const defined = new Set([
      ...[...css.matchAll(/(--[\w-]+)\s*:/g)].map((m) => m[1]),
      ...strings.filter((text) => /^--[\w-]+$/.test(text)),
    ]);
    const used = new Set(
      [...`${css}\n${strings.join("\n")}`.matchAll(/var\((--[\w-]+)/g)].map((m) => m[1]),
    );
    expect([...used].filter((name) => !defined.has(name))).toEqual([]);
  });
});

function luminance(hex: string): number {
  const channels = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
  const [r = 0, g = 0, b = 0] = channels.map((c) =>
    c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4,
  );
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a: string, b: string): number {
  const [light, dark] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return ((light ?? 0) + 0.05) / ((dark ?? 0) + 0.05);
}

describe("colour contrast", () => {
  const token = (name: string): string => {
    const value = new RegExp(`${name}:\\s*(#[0-9a-f]{6})\\b`, "i").exec(read(TOKENS))?.[1];
    if (value === undefined) {
      throw new Error(`${name} is not a six-digit colour in ${TOKENS}`);
    }
    return value;
  };

  it.each([
    ["--color-text", "--color-bg"],
    ["--color-text", "--color-surface-3"],
    ["--color-text-muted", "--color-surface"],
    ["--color-text-muted", "--color-surface-3"],
    ["--color-on-accent", "--brand-accent"],
    ["--color-on-accent", "--brand-accent-2"],
    ["--color-on-accent", "--dow4-accent"],
    ["--color-on-accent", "--dow4-accent-2"],
    ["--brand-accent", "--color-surface"],
    ["--dow4-accent", "--color-surface"],
    ["--color-win", "--color-surface"],
    ["--color-loss", "--color-surface"],
    ["--color-other", "--color-surface"],
    ["--color-info", "--color-surface-2"],
    ["--color-warn", "--color-surface-2"],
    ["--color-critical", "--color-surface-2"],
  ])("%s on %s passes WCAG AA for body text", (fg, bg) => {
    expect(contrast(token(fg), token(bg))).toBeGreaterThanOrEqual(4.5);
  });
});

describe("translations", () => {
  it("leave no user-visible text in a component", () => {
    const VISIBLE_ATTRIBUTES = new Set(["aria-label", "title", "alt", "placeholder", "label"]);
    const offending = SOURCES.filter(
      (p) => p.endsWith(".tsx") && !DICTIONARIES.includes(p),
    ).flatMap((path) => {
      const source = ts.createSourceFile(path, read(path), ts.ScriptTarget.Latest, true);
      const found: string[] = [];
      const visit = (node: ts.Node) => {
        if (ts.isJsxText(node) && /\p{L}/u.test(node.text)) {
          found.push(`${path}: ${node.text.trim()}`);
        }
        if (
          ts.isJsxAttribute(node) &&
          VISIBLE_ATTRIBUTES.has(node.name.getText(source)) &&
          node.initializer !== undefined &&
          ts.isStringLiteral(node.initializer) &&
          /\p{L}/u.test(node.initializer.text)
        ) {
          found.push(`${path}: ${node.name.getText(source)}="${node.initializer.text}"`);
        }
        ts.forEachChild(node, visit);
      };
      visit(source);
      return found;
    });
    expect(offending).toEqual([]);
  });
});
