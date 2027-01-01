/// <reference types="node" />
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { transform } from "lightningcss";
import ts from "typescript";
import { describe, expect, it } from "vitest";
import { ALL_ACCENTS } from "./accents";
import { ALL_THEMES, DEFAULT_THEME, THEMES } from "./themes";

const SRC = join(process.cwd(), "src");
const TOKENS = "theme/tokens.css";
const DICTIONARIES = ["i18n/en.tsx", "i18n/fr.tsx"];

function files(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    return entry.isDirectory() ? files(path) : [relative(SRC, path).replaceAll("\\", "/")];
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

/** The one width at which layouts change. Anything wider is a desktop, a tablet included. */
const PHONE = "@media (width < 56rem)";
/** The one width a layout may grow a dense effect back at, and only when the system allows it. */
const FROST = "@media (width >= 56rem) and (prefers-reduced-transparency: no-preference)";
const MEDIA_QUERIES = new Set([
  PHONE,
  FROST,
  "@media (pointer: coarse)",
  "@media (prefers-reduced-motion: reduce)",
]);
/** iPhone 18 Pro, the narrower reference phone. A size above it must give way on a phone. */
const SMALLEST_PHONE_PX = 402;
const SPACING_PROPERTY = /^(?:gap|row-gap|column-gap|margin|padding)(?:-[a-z-]+)?$/;
const SPACING_TOKEN = /^--(?:space-\d+|page-gutter|page-inset)$/;

interface Declaration {
  where: string;
  property: string;
  value: string;
}

function declarations(path: string): Declaration[] {
  const css = withoutComments(read(path));
  return [...css.matchAll(/([a-z-]+)\s*:\s*([^;{}]+);/g)].map((m) => ({
    where: `${path}:${String(css.slice(0, m.index).split("\n").length)}`,
    property: m[1] ?? "",
    value: (m[2] ?? "").replace(/\s+/g, " ").trim(),
  }));
}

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
          .filter(({ line }) => ![`${PHONE} {`, `${FROST} {`].includes(line.trim()))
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

describe("stylesheets", () => {
  it.each(ALL.filter((p) => p.endsWith(".css")))("%s parses with every brace closed", (path) => {
    const css = withoutComments(read(path));
    let depth = 0;
    const stray = css.split("\n").flatMap((line, i) => {
      depth += (line.match(/\{/g) ?? []).length - (line.match(/\}/g) ?? []).length;
      return depth < 0 ? [`${path}:${String(i + 1)}`] : [];
    });
    expect(stray).toEqual([]);
    expect(depth).toBe(0);
    expect(() =>
      transform({ filename: path, code: Buffer.from(css), errorRecovery: false }),
    ).not.toThrow();
  });

  it("change layout only at the phone width, for a coarse pointer, or for reduced motion", () => {
    const queries = STYLESHEETS.flatMap((path) =>
      [...withoutComments(read(path)).matchAll(/@media[^{]*/g)].map((m) => ({
        path,
        query: m[0].trim(),
      })),
    );
    expect(queries.filter(({ query }) => !MEDIA_QUERIES.has(query))).toEqual([]);
  });

  it("space elements with the spacing scale only", () => {
    const offending = STYLESHEETS.filter((p) => p !== TOKENS)
      .flatMap(declarations)
      .filter(({ property }) => SPACING_PROPERTY.test(property))
      .filter(({ value }) =>
        [...value.matchAll(/var\((--[\w-]+)/g)].some((m) => !SPACING_TOKEN.test(m[1] ?? "")),
      )
      .map(({ where, property, value }) => `${where} ${property}: ${value}`);
    expect(offending).toEqual([]);
  });

  it("size to the height Safari leaves, not to the screen behind its bars", () => {
    // In Safari `vh` is the height with its bars hidden, so `100vh` runs under them.
    const offending = STYLESHEETS.flatMap(declarations)
      .filter(({ value }) => /\d(?:vh|vmin|vmax)\b/.test(value))
      .map(({ where, property, value }) => `${where} ${property}: ${value}`);
    expect(offending).toEqual([]);
  });

  it("keep the page out of the notch, or pad it with the safe areas", () => {
    const covers = /viewport-fit\s*=\s*cover/.test(
      readFileSync(join(SRC, "..", "index.html"), "utf8"),
    );
    const padded = STYLESHEETS.some((path) => read(path).includes("env(safe-area-inset-"));
    expect(!covers || padded).toBe(true);
  });

  it("never force a phone to scroll sideways with a fixed size", () => {
    const pixels = new Map(
      [...read(TOKENS).matchAll(/(--size-[\w-]+):\s*(\d+)px;/g)].map((m) => [m[1], Number(m[2])]),
    );
    const offending = STYLESHEETS.filter((p) => p !== TOKENS)
      .flatMap(declarations)
      .filter(({ property }) =>
        /^(?:width|min-width|flex|flex-basis|grid-template-columns)$/.test(property),
      )
      .filter(({ value }) =>
        [...value.matchAll(/var\((--size-[\w-]+)\)/g)].some(
          (m) =>
            (pixels.get(m[1]) ?? 0) > SMALLEST_PHONE_PX && !value.includes(`min(100%, ${m[0]})`),
        ),
      )
      .map(({ where, property, value }) => `${where} ${property}: ${value}`);
    expect(offending).toEqual([]);
  });
});

function luminance(hex: string): number {
  const channels = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
  const [r = 0, g = 0, b = 0] = channels.map((c) =>
    c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4,
  );
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** `hex` mixed that far towards `towards`, the way `color-mix(in srgb, ...)` does it. */
function shade(hex: string, share: number, towards = "#000000"): string {
  const channel = (from: string, at: number) =>
    Math.round(
      parseInt(from.slice(at, at + 2), 16) * share +
        parseInt(towards.slice(at, at + 2), 16) * (1 - share),
    );
  return `#${[1, 3, 5].map((at) => channel(hex, at).toString(16).padStart(2, "0")).join("")}`;
}

function contrast(a: string, b: string): number {
  const [light, dark] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return ((light ?? 0) + 0.05) / ((dark ?? 0) + 0.05);
}

/** The declarations of each `[data-theme="name"]` block of the tokens file, the default one included. */
function themeBlocks(): Map<string, string> {
  const found = new Map<string, string>();
  for (const m of withoutComments(read(TOKENS)).matchAll(
    /(?:\[data-theme="([\w-]+)"\][^{}]*)+\{([^}]*)\}/g,
  )) {
    const name = /\[data-theme="([\w-]+)"\]/.exec(m[0])?.[1];
    if (name !== undefined) {
      found.set(name, `${found.get(name) ?? ""}\n${m[2] ?? ""}`);
    }
  }
  return found;
}

/** The six-digit colour `name` resolves to in `theme`. */
function themeColour(theme: string, name: string): string {
  const css = withoutComments(read(TOKENS));
  const root = /:root\b[^{}]*\{([^}]*)\}/g;
  const declarations = [...css.matchAll(root)].map((m) => m[1] ?? "").join("\n");
  const block = `${declarations}\n${themeBlocks().get(theme) ?? ""}`;
  const matches = [...block.matchAll(new RegExp(`${name}:\\s*([^;]+);`, "gi"))];
  const declared = matches.at(-1)?.[1] ?? "";
  const value = /^#[0-9a-f]{6}$/i.test(declared.trim())
    ? declared.trim()
    : /^#[0-9a-f]{6}\b/i.exec(declared.trim())?.[0];
  if (value === undefined) {
    const mixed = /color-mix\(in srgb,\s*(#[0-9a-f]{6})\s+(\d+)%,/i.exec(declared);
    const [base, share] = [mixed?.[1], Number(mixed?.[2])];
    if (base !== undefined && !Number.isNaN(share)) return shade(base, share / 100);
  }
  if (value === undefined) {
    throw new Error(`${name} is not a six-digit colour in the ${theme} theme of ${TOKENS}`);
  }
  return value;
}

function sakuraGlassSurfaceAlpha(): number {
  const block = themeBlocks().get("sakura") ?? "";
  const fill =
    /--glass-surface-fill:\s*color-mix\(in\s+\w+,\s*var\(--color-surface\)\s+(\d+)%,\s*transparent\);/i.exec(
      block,
    );
  if (fill === null) {
    throw new Error("Sakura glass surface fill must mix color-surface with transparent");
  }
  return Number(fill[1]) / 100;
}

function sakuraGlassStop(): string {
  const block = themeBlocks().get("sakura") ?? "";
  const sheen =
    /--glass-sheen:\s*color-mix\(in\s+\w+,\s*var\(--color-text\)\s+(\d+)%,\s*transparent\);/i.exec(
      block,
    );
  if (sheen === null) throw new Error("Sakura glass sheen must mix color-text with transparent");
  const alpha = Number(sheen[1]) / 100;
  const surface = shade(
    themeColour("sakura", "--color-surface"),
    sakuraGlassSurfaceAlpha(),
    themeColour("sakura", "--color-bg"),
  );
  return shade(themeColour("sakura", "--color-text"), alpha, surface);
}

describe("themes", () => {
  it("has a block for each theme the server knows, and no other", () => {
    expect([...themeBlocks().keys()].sort()).toEqual([...ALL_THEMES].sort());
  });

  it.each(ALL_THEMES)("%s declares its registered color scheme", (theme) => {
    const block = themeBlocks().get(theme) ?? "";
    expect(block).toMatch(new RegExp(`color-scheme:\\s*${THEMES[theme].colorScheme}\\s*;`));
  });

  /** The variant `Theme` carries `#[default]` on, read from the Rust source: the server and the UI must agree. */
  it("agree with the server on which theme is the default", () => {
    const source = readFileSync(
      join(SRC, "..", "..", "crates", "studio", "src", "preferences.rs"),
      "utf8",
    );
    const block = /pub enum Theme \{([^}]*)\}/.exec(source)?.[1] ?? "";
    const variant = /#\[default\]\s*(?:\/\/[^\n]*\n\s*)?([A-Z]\w*)/.exec(block)?.[1];
    const value = variant?.replace(/([a-z0-9])([A-Z])/g, "$1-$2").toLowerCase();
    expect(value).toBe(DEFAULT_THEME);
    expect(variant, "a Theme with no #[default] variant").toBeDefined();
  });

  it("wear the default theme before the page sets one", () => {
    expect(withoutComments(read(TOKENS))).toMatch(
      new RegExp(`:root[^{]*\\[data-theme="${DEFAULT_THEME}"\\]`),
    );
  });

  it("keeps the sakura glass surface fill between 68% and 72% alpha", () => {
    const alpha = sakuraGlassSurfaceAlpha();
    expect(alpha).toBeGreaterThanOrEqual(0.68);
    expect(alpha).toBeLessThanOrEqual(0.72);
  });
});

const TEXT_PAIRS = [
  ["--color-text", "--color-bg"],
  ["--color-text", "--color-surface-3"],
  ["--color-text-muted", "--color-surface"],
  ["--color-text-muted", "--color-surface-3"],
  ["--color-win", "--color-surface"],
  ["--color-loss", "--color-surface"],
  ["--color-other", "--color-surface"],
  ["--color-info", "--color-surface-2"],
  ["--color-warn", "--color-surface-2"],
  ["--color-critical", "--color-surface-2"],
  ["--color-on-accent", "--color-critical"],
] as const;

const VIDEO_PAIRS = [
  ["--color-on-video", "--color-video"],
  ["--color-on-video-muted", "--color-video"],
  ["--color-on-video-good", "--color-video"],
  ["--color-on-video-info", "--color-video"],
  ["--color-on-video-warn", "--color-video"],
  ["--color-on-video-critical", "--color-video"],
] as const;

const FACTION_TOKENS = [
  "--dow4-faction-space-marines",
  "--dow4-faction-orks",
  "--dow4-faction-necrons",
  "--dow4-faction-adeptus-mechanicus",
  "--wow-class-death-knight",
  "--wow-class-demon-hunter",
  "--wow-class-druid",
  "--wow-class-evoker",
  "--wow-class-hunter",
  "--wow-class-mage",
  "--wow-class-monk",
  "--wow-class-paladin",
  "--wow-class-priest",
  "--wow-class-rogue",
  "--wow-class-shaman",
  "--wow-class-warlock",
  "--wow-class-warrior",
  "--lol-champion",
  "--lol-team-blue",
  "--lol-team-red",
  "--faction-unknown",
] as const;
const TEXT_COLOURS = [...new Set(TEXT_PAIRS.map(([foreground]) => foreground))];

describe("colour contrast", () => {
  it.each(ALL_THEMES.flatMap((theme) => TEXT_PAIRS.map(([fg, bg]) => [theme, fg, bg] as const)))(
    "%s: %s on %s passes WCAG AA for body text",
    (theme, fg, bg) => {
      expect(contrast(themeColour(theme, fg), themeColour(theme, bg))).toBeGreaterThanOrEqual(4.5);
    },
  );

  it.each(ALL_THEMES.flatMap((theme) => VIDEO_PAIRS.map(([fg, bg]) => [theme, fg, bg] as const)))(
    "%s: %s on %s keeps video text and annotations readable",
    (theme, fg, bg) => {
      expect(contrast(themeColour(theme, fg), themeColour(theme, bg))).toBeGreaterThanOrEqual(4.5);
    },
  );

  it.each(
    ["grimdark", "high-fantasy"].flatMap((theme) =>
      FACTION_TOKENS.map((token) => [theme, token] as const),
    ),
  )("%s: %s keeps faction icons visible on their surfaces", (theme, token) => {
    const faction = themeColour(theme, token);
    const surface = themeColour(theme, "--color-surface");
    const surface2 = themeColour(theme, "--color-surface-2");
    const surface3 = themeColour(theme, "--color-surface-3");
    const backgrounds = [
      surface,
      surface2,
      surface3,
      shade(faction, 0.14, surface),
      shade(faction, 0.26, surface),
      shade(faction, 0.14, surface2),
    ];
    for (const background of backgrounds) {
      expect(contrast(faction, background), `${token} on ${background}`).toBeGreaterThanOrEqual(3);
    }
  });

  it.each(["--color-border", "--color-border-strong"] as const)(
    "sakura: %s has at least 3:1 contrast on the surface",
    (foreground) => {
      expect(
        contrast(themeColour("sakura", foreground), themeColour("sakura", "--color-surface")),
      ).toBeGreaterThanOrEqual(3);
    },
  );

  it.each(TEXT_COLOURS.filter((colour) => colour !== "--color-on-accent"))(
    "sakura: %s passes WCAG AA on the composited glass stop",
    (foreground) => {
      const stop = sakuraGlassStop();
      expect(contrast(themeColour("sakura", foreground), stop)).toBeGreaterThanOrEqual(4.5);
    },
  );

  /* `--color-on-accent` only ever sits on an accent fill, never on glass: its own pair is the accent one above. */
  it("sakura: --color-on-accent is not asked to read on the glass stop", () => {
    expect(TEXT_COLOURS).toContain("--color-on-accent");
  });
});

describe("accent palettes", () => {
  it("map each accent the server knows to the theme's palette, and no other", () => {
    const mapped = [
      ...withoutComments(read(TOKENS)).matchAll(
        /\[data-accent="(\w+)"\]\s*\{\s*--accent: var\(--palette-\1\);\s*--accent-2: var\(--palette-\1-2\);\s*\}/g,
      ),
    ].map((m) => m[1]);
    expect(mapped.sort()).toEqual([...ALL_ACCENTS].sort());
  });

  it.each(ALL_THEMES.flatMap((theme) => ALL_ACCENTS.map((accent) => [theme, accent] as const)))(
    "%s: %s keeps the text on it, and itself on a surface, at 4.5:1",
    (theme, accent) => {
      const onAccent = themeColour(theme, "--color-on-accent");
      const first = themeColour(theme, `--palette-${accent}`);
      expect(contrast(onAccent, first)).toBeGreaterThanOrEqual(4.5);
      expect(
        contrast(onAccent, themeColour(theme, `--palette-${accent}-2`)),
      ).toBeGreaterThanOrEqual(4.5);
      expect(contrast(first, themeColour(theme, "--color-surface"))).toBeGreaterThanOrEqual(4.5);
      if (theme === "sakura") {
        expect(contrast(first, sakuraGlassStop())).toBeGreaterThanOrEqual(4.5);
      }
    },
  );

  it("is chosen by the player, not set by a game", () => {
    expect(read(TOKENS)).not.toMatch(/\[data-game/);
    expect(ALL.filter((p) => !isTest(p) && read(p).includes("data-game"))).toEqual([]);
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

describe("vocabulary", () => {
  /** What a game calls its items lives in the registry of `games.ts`. A key is not a match. */
  const GAME_ITEM = /\b(?:match(?:es|s)?|parties?)\b/iu;

  function visibleTexts(path: string, code = read(path)): string[] {
    const source = ts.createSourceFile(path, code, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
    const found: string[] = [];
    const visit = (node: ts.Node) => {
      if (ts.isStringLiteralLike(node) || ts.isTemplateLiteralToken(node) || ts.isJsxText(node)) {
        found.push(node.text);
      }
      ts.forEachChild(node, visit);
    };
    visit(source);
    return found;
  }

  it("names no item of a game in the dictionaries: the registry gives the noun", () => {
    const offending = DICTIONARIES.flatMap((path) =>
      visibleTexts(path)
        .filter((text) => GAME_ITEM.test(text))
        .map((text) => `${path}: ${text}`),
    );
    expect(offending).toEqual([]);
  });

  it("sees the words it forbids, and only them", () => {
    const sees = (text: string) =>
      visibleTexts("x.tsx", `const a = ${JSON.stringify(text)};`).filter((t) => GAME_ITEM.test(t));
    expect(sees("No matches yet")).toHaveLength(1);
    expect(sees("Aucune partie pour l’instant")).toHaveLength(1);
    expect(sees("Les deux mots de passe diffèrent, mismatch")).toEqual([]);
    expect(sees("Its matchup, a match-up")).toHaveLength(1);
    expect(visibleTexts("x.tsx", "const a = <p>Played a Match today</p>;")).toEqual([
      "Played a Match today",
    ]);
  });
});
