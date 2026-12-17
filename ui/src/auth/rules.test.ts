import { describe, expect, it } from "vitest";
import { formatWait, loginPath, newPasswordProblem, passwordStrength, safeNext } from "./rules";

describe("passwordStrength", () => {
  it("grades length first, then variety", () => {
    expect(passwordStrength("")).toBe("too_short");
    expect(passwordStrength("Ab1!xyz")).toBe("too_short");
    expect(passwordStrength("abcdefgh")).toBe("weak");
    expect(passwordStrength("abcdefgh12")).toBe("weak");
    expect(passwordStrength("Abcdefgh12")).toBe("fair");
    expect(passwordStrength("correcthorse")).toBe("weak");
    expect(passwordStrength("correct horse")).toBe("fair");
    expect(passwordStrength("Abcdefgh12!")).toBe("strong");
    expect(passwordStrength("correct horse battery 9")).toBe("strong");
  });

  it("counts characters as the server does, not UTF-16 units", () => {
    expect(passwordStrength("🎮🎮🎮🎮🎮🎮🎮")).toBe("too_short");
    expect(passwordStrength("éééééééé")).toBe("weak");
  });
});

describe("newPasswordProblem", () => {
  it("wants 8 characters and the same password twice", () => {
    expect(newPasswordProblem("short", "short")).toBe("too_short");
    expect(newPasswordProblem("long enough", "long enougj")).toBe("mismatch");
    expect(newPasswordProblem("long enough", "long enough")).toBeNull();
  });
});

describe("after login", () => {
  it("goes back only to a page of this site", () => {
    expect(safeNext("/matches/dow4/S1?t=4")).toBe("/matches/dow4/S1?t=4");
    expect(safeNext(null)).toBe("/");
    expect(safeNext("https://evil.example")).toBe("/");
    expect(safeNext("//evil.example")).toBe("/");
    expect(safeNext("/\\evil.example")).toBe("/");
  });

  it("remembers the page asked for", () => {
    expect(loginPath({ pathname: "/", search: "" })).toBe("/login");
    expect(loginPath({ pathname: "/matches/dow4/S1", search: "?t=4" })).toBe(
      "/login?next=%2Fmatches%2Fdow4%2FS1%3Ft%3D4",
    );
  });
});

describe("formatWait", () => {
  it("says seconds under a minute and whole minutes above", () => {
    expect(formatWait(0, "en")).toBe("1 second");
    expect(formatWait(42, "en")).toBe("42 seconds");
    expect(formatWait(60, "en")).toBe("1 minute");
    expect(formatWait(841, "en")).toBe("15 minutes");
    expect(formatWait(841, "fr")).toBe("15 minutes");
    expect(formatWait(42, "fr")).toBe("42\u00a0secondes");
  });
});
