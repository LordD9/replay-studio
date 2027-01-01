import { describe, expect, it } from "vitest";
import type { Theme } from "./api/generated/Theme";
import { ALL_THEMES, DEFAULT_THEME, THEMES, themeOf } from "./themes";

describe("themeOf", () => {
  it("is glass when nothing is chosen, and before the server answers", () => {
    expect(DEFAULT_THEME).toBe("glass");
    expect(themeOf(undefined)).toBe("glass");
  });

  it("is the player's choice", () => {
    expect(themeOf({ theme: "glass" })).toBe("glass");
    expect(themeOf({ theme: "neon" })).toBe("neon");
    expect(themeOf({ theme: "grimdark" })).toBe("grimdark");
    expect(themeOf({ theme: "high-fantasy" })).toBe("high-fantasy");
  });
});

describe("themes", () => {
  it("offers every theme once", () => {
    expect([...ALL_THEMES].sort()).toEqual(["glass", "grimdark", "high-fantasy", "neon"]);
    expect(new Set(ALL_THEMES).size).toBe(ALL_THEMES.length);
  });

  it("declares the color scheme of every theme", () => {
    expect(THEMES).toEqual({
      glass: { colorScheme: "dark" },
      neon: { colorScheme: "dark" },
      grimdark: { colorScheme: "dark" },
      "high-fantasy": { colorScheme: "light" },
    });
  });

  it("has a runtime value for every generated Theme", () => {
    const themes: Theme[] = ["glass", "neon", "grimdark", "high-fantasy"];
    expect(themes.every((theme) => theme in THEMES)).toBe(true);
  });
});
