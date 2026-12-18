import type { Locale } from "../i18n";
import { paths } from "../paths";

/** The server's limits, in characters. */
export const USERNAME_MAX = 64;
export const PASSWORD_MIN = 8;
export const PASSWORD_MAX = 1024;

export type Strength = "too_short" | "weak" | "fair" | "strong";

/** A hint only: the server checks the length, nothing else. */
export function passwordStrength(password: string): Strength {
  const length = Array.from(password).length;
  if (length < PASSWORD_MIN) {
    return "too_short";
  }
  const kinds = [/\p{Ll}/u, /\p{Lu}/u, /\p{N}/u, /[^\p{L}\p{N}]/u].filter((kind) =>
    kind.test(password),
  ).length;
  const score = kinds + (length >= 12 ? 1 : 0) + (length >= 16 ? 1 : 0);
  return score <= 2 ? "weak" : score === 3 ? "fair" : "strong";
}

/** What to fix in a new password before sending it. The UI words it. Inputs stop at `PASSWORD_MAX`. */
export type PasswordProblem = "too_short" | "mismatch";

export function newPasswordProblem(password: string, confirm: string): PasswordProblem | null {
  if (Array.from(password).length < PASSWORD_MIN) {
    return "too_short";
  }
  return password === confirm ? null : "mismatch";
}

/** Where to go after login: a path of this site, never another origin. */
export function safeNext(next: string | null): string {
  return next !== null && next.startsWith("/") && !next.startsWith("//") && !next.includes("\\")
    ? next
    : "/";
}

export function loginPath(asked: { pathname: string; search: string }): string {
  const target = `${asked.pathname}${asked.search}`;
  return target === paths.matches
    ? paths.login
    : `${paths.login}?${new URLSearchParams({ next: target }).toString()}`;
}

/** `Retry-After` as the player reads it: seconds under a minute, whole minutes above. */
export function formatWait(seconds: number, locale: Locale): string {
  const minutes = Math.ceil(seconds / 60);
  const [value, unit] = seconds < 60 ? [Math.max(1, seconds), "second"] : [minutes, "minute"];
  return new Intl.NumberFormat(locale, { style: "unit", unit, unitDisplay: "long" }).format(value);
}
