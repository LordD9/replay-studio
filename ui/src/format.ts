import type { PlayerSummary } from "./api/generated/PlayerSummary";

export function formatDuration(seconds: number): string {
  const total = Math.max(0, Math.round(seconds));
  const minutes = Math.floor(total / 60);
  return `${String(minutes).padStart(2, "0")}:${String(total % 60).padStart(2, "0")}`;
}

export function formatRange(startS: number, endS: number): string {
  return `${formatDuration(startS)} to ${formatDuration(endS)}`;
}

/** `started_at` is `YYYY-MM-DDTHH:mm:ss` in the player's local time, so it is shown as written. */
export function formatDate(startedAt: string | null): string {
  return startedAt === null ? "Unknown date" : startedAt.slice(0, 16).replace("T", " ");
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
export const ciProbe = 1;
