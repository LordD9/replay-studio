import type { Account } from "./generated/Account";
import type { Accent } from "./generated/Accent";
import type { AgentConfig } from "./generated/AgentConfig";
import type { AgentConfigUpdate } from "./generated/AgentConfigUpdate";
import type { AnalysisStatus } from "./generated/AnalysisStatus";
import type { AuthState } from "./generated/AuthState";
import type { Device } from "./generated/Device";
import type { DeviceId } from "./generated/DeviceId";
import type { Game } from "./generated/Game";
import type { GlobalStoragePolicy } from "./generated/GlobalStoragePolicy";
import type { GlobalStorageReport } from "./generated/GlobalStorageReport";
import type { Language } from "./generated/Language";
import type { MinimapBox } from "./generated/MinimapBox";
import type { MinimapColours } from "./generated/MinimapColours";
import type { MatchSummary } from "./generated/MatchSummary";
import type { NewDevice } from "./generated/NewDevice";
import type { Pin } from "./generated/Pin";
import type { PinId } from "./generated/PinId";
import type { Preferences } from "./generated/Preferences";
import type { Processing } from "./generated/Processing";
import type { Reception } from "./generated/Reception";
import type { RecordBaseline } from "./generated/RecordBaseline";
import type { RetentionPolicy } from "./generated/RetentionPolicy";
import type { Span } from "./generated/Span";
import type { StorageReport } from "./generated/StorageReport";
import type { StoredMatch } from "./generated/StoredMatch";
import type { Theme } from "./generated/Theme";
import { ALL_GAMES } from "../games";

const LIST_LIMIT = 200;

export class ApiError extends Error {
  readonly status: number;
  /** From `Retry-After`, sent with a `429`. */
  readonly retryAfterS: number | null;

  constructor(status: number, message: string, retryAfterS: number | null = null) {
    super(message);
    this.name = "ApiError";
    this.status = status;
    this.retryAfterS = retryAfterS;
  }
}

/** No answer at all: the server is off, asleep, or the network is down. */
export class Unreachable extends Error {
  constructor(cause: unknown) {
    super(cause instanceof Error ? cause.message : String(cause));
    this.name = "Unreachable";
  }
}

export function isUnauthorized(error: unknown): boolean {
  return error instanceof ApiError && error.status === 401;
}

async function errorFrom(response: Response): Promise<ApiError> {
  const body: unknown = await response.json().catch(() => null);
  const message =
    typeof body === "object" && body !== null && "error" in body && typeof body.error === "string"
      ? body.error
      : `${String(response.status)} ${response.statusText}`.trim();
  const wait = Number.parseInt(response.headers.get("Retry-After") ?? "", 10);
  return new ApiError(response.status, message, Number.isNaN(wait) ? null : wait);
}

interface Send {
  body?: unknown;
  /** Only the first-run setup sends one: the server's `REPLAY_STUDIO_TOKEN`. */
  bearer?: string;
}

/** The browser adds the session cookie. In the Windows app, its proxy adds the device token. */
export async function send(
  method: string,
  path: string,
  { body, bearer }: Send = {},
): Promise<unknown> {
  const headers = new Headers({ Accept: "application/json" });
  if (bearer !== undefined) {
    headers.set("Authorization", `Bearer ${bearer}`);
  }
  const init: RequestInit = { method, headers };
  if (body !== undefined) {
    headers.set("Content-Type", "application/json");
    init.body = JSON.stringify(body);
  }
  const response = await fetch(path, init).catch((cause: unknown) => {
    throw new Unreachable(cause);
  });
  if (!response.ok) {
    throw await errorFrom(response);
  }
  return response.status === 204 ? null : response.json();
}

export async function fetchMatches(game: Game | undefined): Promise<MatchSummary[]> {
  const query = new URLSearchParams({ limit: String(LIST_LIMIT) });
  if (game !== undefined) {
    query.set("game", game);
  }
  return (await send("GET", `/api/v1/matches?${query.toString()}`)) as MatchSummary[];
}

export async function fetchMatch(game: Game, id: string): Promise<StoredMatch> {
  return (await send("GET", matchPath(game, id))) as StoredMatch;
}

export interface Credentials {
  username: string;
  password: string;
}

export async function fetchAuthState(): Promise<AuthState> {
  return (await send("GET", "/api/v1/auth/state")) as AuthState;
}

export async function setUp(bootstrap: string, credentials: Credentials): Promise<Account> {
  return (await send("POST", "/api/v1/auth/setup", {
    body: credentials,
    bearer: bootstrap,
  })) as Account;
}

export async function logIn(credentials: Credentials): Promise<Account> {
  return (await send("POST", "/api/v1/auth/login", { body: credentials })) as Account;
}

export async function logOut(): Promise<void> {
  await send("POST", "/api/v1/auth/logout");
}

export async function changePassword(current: string, next: string): Promise<void> {
  await send("POST", "/api/v1/auth/password", {
    body: { current_password: current, new_password: next },
  });
}

export async function fetchDevices(): Promise<Device[]> {
  return (await send("GET", "/api/v1/auth/devices")) as Device[];
}

export async function createDevice(name: string): Promise<NewDevice> {
  return (await send("POST", "/api/v1/auth/devices", { body: { name } })) as NewDevice;
}

export async function revokeDevice(id: DeviceId): Promise<void> {
  await send("DELETE", `/api/v1/auth/devices/${String(id)}`);
}

function matchPath(game: Game, id: string): string {
  return `/api/v1/matches/${game}/${encodeURIComponent(id)}`;
}

/** `null` pins the whole match. */
export async function addPin(game: Game, id: string, span: Span | null): Promise<Pin> {
  return (await send("POST", `${matchPath(game, id)}/pins`, { body: { span } })) as Pin;
}

export async function removePin(game: Game, id: string, pin: PinId): Promise<void> {
  await send("DELETE", `${matchPath(game, id)}/pins/${String(pin)}`);
}

export async function fetchStorage(): Promise<StorageReport[]> {
  return (await send("GET", "/api/v1/storage")) as StorageReport[];
}

export async function fetchGlobalStorage(): Promise<GlobalStorageReport> {
  return (await send("GET", "/api/v1/storage/global")) as GlobalStorageReport;
}

export async function fetchReceptions(): Promise<Reception[]> {
  return (await send("GET", "/api/v1/media/receptions")) as Reception[];
}

export async function fetchProcessing(): Promise<Processing> {
  return (await send("GET", "/api/v1/media/processing")) as Processing;
}

export async function saveStorage(game: Game, policy: RetentionPolicy): Promise<StorageReport> {
  return (await send("PUT", `/api/v1/storage/${game}`, { body: policy })) as StorageReport;
}

export async function saveGlobalStorage(policy: GlobalStoragePolicy): Promise<GlobalStorageReport> {
  return (await send("PUT", "/api/v1/storage/global", { body: policy })) as GlobalStorageReport;
}

export async function fetchPreferences(): Promise<Preferences> {
  return (await send("GET", "/api/v1/preferences")) as Preferences;
}

/** A full replace: send everything the server keeps, not one setting. */
export async function savePreferences(preferences: Preferences): Promise<Preferences> {
  return (await send("PUT", "/api/v1/preferences", { body: preferences })) as Preferences;
}

/** The server's preferences with the language changed and the rest kept. */
export async function withLanguage(language: Language): Promise<Preferences> {
  return { ...(await fetchPreferences()), language };
}

/**
 * What the player set over the minimap: a box (`null` goes back to the built-in crop) and the team
 * colours (`null` is not set). What is left out, the language and the rest are kept.
 */
export interface MinimapChange {
  minimap?: MinimapBox | null;
  minimap_colours?: MinimapColours | null;
}

export async function saveMinimap(change: MinimapChange): Promise<Preferences> {
  return await savePreferences({ ...(await fetchPreferences()), ...change });
}

/**
 * Adds `games` to the games the server shows and keeps the others: another PC may play them. Writes
 * nothing when the server shows them all already.
 */
export async function enableGames(games: readonly Game[]): Promise<Preferences> {
  const current = await fetchPreferences();
  const wanted = ALL_GAMES.filter((g) => current.games.includes(g) || games.includes(g));
  return wanted.length === current.games.length
    ? current
    : await savePreferences({ ...current, games: wanted });
}

/** Replaces the games the server shows, removals included, and keeps the rest of the preferences. */
export async function chooseGames(games: readonly Game[]): Promise<Preferences> {
  return await savePreferences({ ...(await fetchPreferences()), games: [...games] });
}

/** Sets the look of the whole UI and keeps the rest of the preferences. */
export async function chooseTheme(theme: Theme): Promise<Preferences> {
  return await savePreferences({ ...(await fetchPreferences()), theme });
}

/** Sets the accent colour of one game and keeps the rest of the preferences. */
export async function chooseAccent(game: Game, accent: Accent): Promise<Preferences> {
  const current = await fetchPreferences();
  return await savePreferences({ ...current, accents: { ...current.accents, [game]: accent } });
}

/** Coaching agents read it and write their reviews in this language. */
export async function shareLanguage(language: Language): Promise<void> {
  await savePreferences(await withLanguage(language));
}

/** `null` until the player sets an agent up. */
export async function fetchAgent(): Promise<AgentConfig | null> {
  return (await send("GET", "/api/v1/agent")) as AgentConfig | null;
}

export async function saveAgent(update: AgentConfigUpdate): Promise<AgentConfig> {
  return (await send("PUT", "/api/v1/agent", { body: update })) as AgentConfig;
}

export async function removeAgent(): Promise<void> {
  await send("DELETE", "/api/v1/agent");
}

/** Asks the agent to review the match. A run already going is not started twice. */
export async function startAnalysis(game: Game, id: string): Promise<AnalysisStatus> {
  return (await send("POST", `${matchPath(game, id)}/analysis`)) as AnalysisStatus;
}

export async function fetchAnalysis(game: Game, id: string): Promise<AnalysisStatus> {
  return (await send("GET", `${matchPath(game, id)}/analysis`)) as AnalysisStatus;
}

/** Keyed by `all` or a game id. A scope without a baseline is absent. */
export async function fetchRecordBaselines(): Promise<Record<string, RecordBaseline>> {
  return (await send("GET", "/api/v1/record-baselines")) as Record<string, RecordBaseline>;
}

export async function saveRecordBaseline(
  scope: Game | "all",
  baseline: RecordBaseline,
): Promise<RecordBaseline> {
  return (await send("PUT", `/api/v1/record-baselines/${scope}`, {
    body: baseline,
  })) as RecordBaseline;
}

export async function removeRecordBaseline(scope: Game | "all"): Promise<void> {
  await send("DELETE", `/api/v1/record-baselines/${scope}`);
}
