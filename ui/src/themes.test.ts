import { describe, expect, it } from "vitest";
import { ALL_THEMES, DEFAULT_THEME, themeOf } from "./themes";

describe("themeOf", () => {
  it("is neon when nothing is chosen, and before the server answers", () => {
    expect(DEFAULT_THEME).toBe("neon");
    expect(themeOf(undefined)).toBe("neon");
  });

  it("is the player's choice", () => {
    expect(themeOf({ theme: "neon" })).toBe("neon");
  });

  it("lists neon first", () => {
    expect(ALL_THEMES[0]).toBe("neon");
  });
});
