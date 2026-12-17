import { ApiError, Unreachable } from "../api/client";
import type { Locale } from "../i18n";
import type { Messages } from "../i18n/en";
import { formatWait } from "./rules";

/**
 * What a failed auth call tells the player. `byStatus` words the statuses that mean something on
 * this screen. A `429` always says how long to wait. Anything else shows the server's own words.
 */
export function failureText(
  error: unknown,
  m: Messages,
  locale: Locale,
  byStatus: Partial<Record<number, string>> = {},
): string {
  if (error instanceof Unreachable) {
    return m.errors.unreachable;
  }
  if (!(error instanceof ApiError)) {
    return error instanceof Error ? error.message : String(error);
  }
  if (error.status === 429) {
    return error.retryAfterS === null
      ? m.auth.tooManyLater
      : m.auth.tooMany(formatWait(error.retryAfterS, locale));
  }
  return byStatus[error.status] ?? error.message;
}
