import { describe, expect, it } from "vitest";
import { ALL_ACCENTS, accentOf, DEFAULT_ACCENT } from "./accents";

describe("accentOf", () => {
  it("is pink for every game when nothing is chosen, and before the server answers", () => {
    expect(DEFAULT_ACCENT).toBe("pink");
    expect(accentOf("dow4", undefined)).toBe("pink");
    expect(accentOf("wow", { accents: {} })).toBe("pink");
  });

  it("is the player's choice for that game only", () => {
    const preferences = { accents: { wow: "gold" } } as const;
    expect(accentOf("wow", preferences)).toBe("gold");
    expect(accentOf("dow4", preferences)).toBe("pink");
  });

  it("lists the six palettes with pink first", () => {
    expect(ALL_ACCENTS).toEqual(["pink", "gold", "blue", "green", "red", "violet"]);
  });
});
