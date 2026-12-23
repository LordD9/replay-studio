import type { PlayerSummary } from "./api/generated/PlayerSummary";
import type { Locale } from "./i18n";

export function capitalise(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

export function formatDuration(seconds: number): string {
  const total = Math.max(0, Math.round(seconds));
  const minutes = Math.floor(total / 60);
  return `${String(minutes).padStart(2, "0")}:${String(total % 60).padStart(2, "0")}`;
}

/**
 * `started_at` is `YYYY-MM-DDTHH:mm:ss` in the player's local time with no zone. It is read and
 * printed as UTC, so the clock time stays as written whatever the zone of the viewer.
 */
function asWritten(startedAt: string): Date {
  return new Date(`${startedAt.slice(0, 19)}Z`);
}

export function formatDateTime(startedAt: string, locale: Locale): string {
  return new Intl.DateTimeFormat(locale, {
    dateStyle: "medium",
    timeStyle: "short",
    timeZone: "UTC",
  }).format(asWritten(startedAt));
}

export function formatDay(startedAt: string, locale: Locale): string {
  return new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeZone: "UTC" }).format(
    asWritten(startedAt),
  );
}

export function formatTime(startedAt: string, locale: Locale): string {
  return new Intl.DateTimeFormat(locale, { timeStyle: "short", timeZone: "UTC" }).format(
    asWritten(startedAt),
  );
}

/** `createdAt` is UTC, `YYYY-MM-DD HH:MM:SS`. Shown in `timeZone`, the viewer's by default. */
export function formatSavedAt(createdAt: string, locale: Locale, timeZone?: string): string {
  return new Intl.DateTimeFormat(locale, {
    dateStyle: "medium",
    timeStyle: "short",
    ...(timeZone === undefined ? {} : { timeZone }),
  }).format(new Date(`${createdAt.replace(" ", "T")}Z`));
}

export function formatCount(count: number, locale: Locale): string {
  return new Intl.NumberFormat(locale).format(count);
}

export function formatPercent(ratio: number, locale: Locale): string {
  return new Intl.NumberFormat(locale, { style: "percent", maximumFractionDigits: 0 }).format(
    ratio,
  );
}

const BYTE_UNITS = [
  [1e9, "gigabyte"],
  [1e6, "megabyte"],
  [1e3, "kilobyte"],
] as const;

/** Decimal units, as disks and the quota setting count them. */
export function formatBytes(bytes: number, locale: Locale): string {
  const [size, unit] = BYTE_UNITS.find(([size]) => bytes >= size) ?? [1, "byte"];
  return new Intl.NumberFormat(locale, {
    style: "unit",
    unit,
    maximumFractionDigits: 1,
  }).format(bytes / size);
}

/** `12.2 / 13.3 GB`: both in the unit of `size`. */
export function formatBytesOf(sent: number, size: number, locale: Locale): string {
  const [scale] = BYTE_UNITS.find(([scale]) => size >= scale) ?? [1];
  const number = new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(sent / scale);
  return `${number} / ${formatBytes(size, locale)}`;
}

const BIT_UNITS = [
  [1e9, "gigabit"],
  [1e6, "megabit"],
  [1e3, "kilobit"],
] as const;

/** In bits per second, as connections are sold. */
export function formatRate(bytesPerS: number, locale: Locale): string {
  const bits = bytesPerS * 8;
  const [scale, unit] = BIT_UNITS.find(([scale]) => bits >= scale) ?? [1, "bit"];
  return new Intl.NumberFormat(locale, {
    style: "unit",
    unit: `${unit}-per-second`,
    maximumFractionDigits: 1,
  }).format(bits / scale);
}

/** `45 s`, `4 min`, `1 h 05`, like the tray. */
export function formatEta(seconds: number): string {
  if (seconds < 60) {
    return `${String(seconds)} s`;
  }
  if (seconds < 3600) {
    return `${String(Math.ceil(seconds / 60))} min`;
  }
  const minutes = String(Math.floor((seconds % 3600) / 60)).padStart(2, "0");
  return `${String(Math.floor(seconds / 3600))} h ${minutes}`;
}

/** `12 s ago`, `3 min ago`, `2 h ago`, `5 days ago`. */
export function formatAgo(seconds: number, locale: Locale): string {
  const relative = new Intl.RelativeTimeFormat(locale, { numeric: "always", style: "short" });
  if (seconds < 60) {
    return relative.format(-seconds, "second");
  }
  if (seconds < 3600) {
    return relative.format(-Math.floor(seconds / 60), "minute");
  }
  if (seconds < 86_400) {
    return relative.format(-Math.floor(seconds / 3600), "hour");
  }
  return relative.format(-Math.floor(seconds / 86_400), "day");
}

/** Unix seconds, shown in `timeZone`, the viewer's by default. */
export function formatUnix(seconds: number, locale: Locale, timeZone?: string): string {
  return new Intl.DateTimeFormat(locale, {
    dateStyle: "medium",
    timeStyle: "short",
    ...(timeZone === undefined ? {} : { timeZone }),
  }).format(new Date(seconds * 1000));
}

export function humanize(snake: string): string {
  return snake
    .split("_")
    .map((word) => word.charAt(0).toUpperCase() + word.slice(1))
    .join(" ");
}

export interface Team {
  team: string;
  players: PlayerSummary[];
}

export function groupByTeam(players: readonly PlayerSummary[]): Team[] {
  const teams = new Map<string, PlayerSummary[]>();
  for (const player of players) {
    const members = teams.get(player.team);
    if (members) {
      members.push(player);
    } else {
      teams.set(player.team, [player]);
    }
  }
  const hasLocal = (t: Team) => Number(t.players.some((p) => p.is_local));
  return [...teams]
    .map(([team, members]) => ({ team, players: members }))
    .sort((a, b) => hasLocal(b) - hasLocal(a));
}
