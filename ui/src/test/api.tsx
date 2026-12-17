import { QueryClientProvider } from "@tanstack/react-query";
import { render } from "@testing-library/react";
import { MemoryRouter } from "react-router";
import { vi } from "vitest";
import { App } from "../App";
import type { Account } from "../api/generated/Account";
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

/** `GET /api/v1/auth/state` answers `auth`, any other call goes to `handler`. Both are recorded. */
export function stubApi(handler: (call: Call) => Response, auth: AuthState = LOGGED_IN): Call[] {
  const calls: Call[] = [];
  const answer = (call: Call) => (call.url === "/api/v1/auth/state" ? json(auth) : handler(call));
  vi.stubGlobal(
    "fetch",
    vi.fn((url: string, init?: RequestInit) => {
      const call = {
        url,
        method: init?.method ?? "GET",
        body: typeof init?.body === "string" ? init.body : null,
        authorization: new Headers(init?.headers).get("Authorization"),
      };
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
