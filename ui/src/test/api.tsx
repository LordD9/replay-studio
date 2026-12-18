import { QueryClientProvider } from "@tanstack/react-query";
import { render } from "@testing-library/react";
import { MemoryRouter } from "react-router";
import { vi } from "vitest";
import { App } from "../App";
import type { Account } from "../api/generated/Account";
import type { AgentConfig } from "../api/generated/AgentConfig";
import type { AuthState } from "../api/generated/AuthState";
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

/**
 * `GET /api/v1/auth/state` answers `auth` and `GET /api/v1/agent` answers `agent` (none set by default),
 * any other call goes to `handler`. All are recorded.
 * `PUT /api/v1/preferences` and `PUT /desktop/language` answer `204` and go to `sharedPreferences`.
 */
export function stubApi(
  handler: (call: Call) => Response,
  auth: AuthState = LOGGED_IN,
  agent: AgentConfig | null = null,
): Call[] {
  const calls: Call[] = [];
  sharedPreferences.length = 0;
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
      if (
        (call.url === "/api/v1/preferences" || call.url === "/desktop/language") &&
        call.method === "PUT"
      ) {
        sharedPreferences.push(call.body ?? "");
        return Promise.resolve(new Response(null, { status: 204 }));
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
