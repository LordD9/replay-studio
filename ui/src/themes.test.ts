import { describe, expect, it } from "vitest";
import { ALL_THEMES, DEFAULT_THEME, themeOf } from "./themes";

describe("themeOf", () => {
  it("is glass when nothing is chosen, and before the server answers", () => {
    expect(DEFAULT_THEME).toBe("glass");
    expect(themeOf(undefined)).toBe("glass");
  });

  it("is the player's choice", () => {
    expect(themeOf({ theme: "glass" })).toBe("glass");
    expect(themeOf({ theme: "neon" })).toBe("neon");
  });

  it("offers glass and neon", () => {
    expect([...ALL_THEMES].sort()).toEqual(["glass", "neon"]);
  });
});
