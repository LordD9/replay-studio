import { QueryClientProvider } from "@tanstack/react-query";
import { render } from "@testing-library/react";
import { MemoryRouter } from "react-router";
import { vi } from "vitest";
import { App } from "../App";
import type { Account } from "../api/generated/Account";
import type { AgentConfig } from "../api/generated/AgentConfig";
import type { AuthState } from "../api/generated/AuthState";
import type { Preferences } from "../api/generated/Preferences";
import type { RecordBaseline } from "../api/generated/RecordBaseline";
import { createQueryClient } from "../api/queries";

export interface Call {
  url: string;
  method: string;
  body: string | null;
  authorization: string | null;
}

export function json(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json" },
  });
}

export const ADMIN: Account = {
  id: 1,
  username: "taurine",
  role: "admin",
  created_at: "2026-12-01 09:00:00",
};

export const LOGGED_IN: AuthState = { state: "logged_in", account: ADMIN };

/**
 * The bodies of `PUT /api/v1/preferences` and `PUT /desktop/language` since the last `stubApi`,
 * kept out of its calls.
 */
export const sharedPreferences: string[] = [];

/** What `GET /api/v1/preferences` answers: English, Dawn of War IV, no minimap box and no team colours at each `stubApi`, then the last `PUT`. */
export let storedPreferences: Preferences = {
  language: "en",
  minimap: null,
  minimap_colours: null,
  games: ["dow4"],
  accents: {},
  theme: "neon",
};

/** Changes what `GET /api/v1/preferences` answers, as if the player had set it from another device. */
export function serverPreferences(patch: Partial<Preferences>): void {
  storedPreferences = { ...storedPreferences, ...patch };
}

const RECORD_BASELINES = "/api/v1/record-baselines";

/**
 * `GET`, `PUT` and `DELETE` on `/api/v1/record-baselines` keep the baselines in memory like the
 * server does, starting empty at each `stubApi`, and stay out of its calls.
 */
export const recordBaselines = new Map<string, RecordBaseline>();

function answerRecordBaselines(call: Call): Response {
  const scope = call.url.slice(RECORD_BASELINES.length + 1);
  if (call.method === "PUT" && call.body !== null) {
    const baseline = JSON.parse(call.body) as RecordBaseline;
    recordBaselines.set(scope, baseline);
    return json(baseline);
  }
  if (call.method === "DELETE") {
    recordBaselines.delete(scope);
    return new Response(null, { status: 204 });
  }
  return json(Object.fromEntries(recordBaselines));
}

/**
 * `GET /api/v1/auth/state` answers `auth` and `GET /api/v1/agent` answers `agent` (none set by default),
 * any other call goes to `handler`. All are recorded.
 * `GET` and `PUT /api/v1/preferences` keep the preferences in `storedPreferences` like the server does, and
 * `PUT /desktop/language` answers `204`. Both `PUT` bodies go to `sharedPreferences`. None is recorded in the calls.
 * The record baseline routes answer from `recordBaselines`.
 */
export function stubApi(
  handler: (call: Call) => Response,
  auth: AuthState = LOGGED_IN,
  agent: AgentConfig | null = null,
): Call[] {
  const calls: Call[] = [];
  sharedPreferences.length = 0;
  storedPreferences = {
    language: "en",
    minimap: null,
    minimap_colours: null,
    games: ["dow4"],
    accents: {},
    theme: "neon",
  };
  recordBaselines.clear();
  const answer = (call: Call) => {
    if (call.url === "/api/v1/auth/state") {
      return json(auth);
    }
    return call.url === "/api/v1/agent" && call.method === "GET" ? json(agent) : handler(call);
  };
  vi.stubGlobal(
    "fetch",
    vi.fn((url: string, init?: RequestInit) => {
      const call = {
        url,
        method: init?.method ?? "GET",
        body: typeof init?.body === "string" ? init.body : null,
        authorization: new Headers(init?.headers).get("Authorization"),
      };
      if (call.url === "/api/v1/preferences") {
        if (call.method === "PUT") {
          sharedPreferences.push(call.body ?? "");
          storedPreferences = JSON.parse(call.body ?? "null") as Preferences;
        }
        return Promise.resolve(json(storedPreferences));
      }
      if (call.url === "/desktop/language" && call.method === "PUT") {
        sharedPreferences.push(call.body ?? "");
        return Promise.resolve(new Response(null, { status: 204 }));
      }
      if (call.url === RECORD_BASELINES || call.url.startsWith(`${RECORD_BASELINES}/`)) {
        return Promise.resolve(answerRecordBaselines(call));
      }
      calls.push(call);
      return Promise.resolve(answer(call));
    }),
  );
  return calls;
}

export function renderApp(route: string) {
  return render(
    <QueryClientProvider client={createQueryClient()}>
      <MemoryRouter initialEntries={[route]}>
        <App />
      </MemoryRouter>
    </QueryClientProvider>,
  );
}
