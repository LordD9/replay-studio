import type { Game } from "./generated/Game";
import type { MatchSummary } from "./generated/MatchSummary";
import type { StoredMatch } from "./generated/StoredMatch";
import { getToken } from "./token";

const LIST_LIMIT = 200;

export class ApiError extends Error {
  readonly status: number;

  constructor(status: number, message: string) {
    super(message);
    this.name = "ApiError";
    this.status = status;
  }
}

export function isUnauthorized(error: unknown): boolean {
  return error instanceof ApiError && error.status === 401;
}

async function errorMessage(response: Response): Promise<string> {
  const body: unknown = await response.json().catch(() => null);
  if (
    typeof body === "object" &&
    body !== null &&
    "error" in body &&
    typeof body.error === "string"
  ) {
    return body.error;
  }
  return `${String(response.status)} ${response.statusText}`.trim();
}

async function getJson(path: string): Promise<unknown> {
  const token = getToken();
  const headers = new Headers({ Accept: "application/json" });
  if (token !== null) {
    headers.set("Authorization", `Bearer ${token}`);
  }
  const response = await fetch(path, { headers });
  if (!response.ok) {
    throw new ApiError(response.status, await errorMessage(response));
  }
  return response.json();
}

export async function fetchMatches(game: Game | undefined): Promise<MatchSummary[]> {
  const query = new URLSearchParams({ limit: String(LIST_LIMIT) });
  if (game !== undefined) {
    query.set("game", game);
  }
  return (await getJson(`/api/v1/matches?${query.toString()}`)) as MatchSummary[];
}

export async function fetchMatch(game: Game, id: string): Promise<StoredMatch> {
  return (await getJson(`/api/v1/matches/${game}/${encodeURIComponent(id)}`)) as StoredMatch;
}
