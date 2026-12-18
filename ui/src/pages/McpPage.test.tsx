import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { DesktopState } from "../api/generated/DesktopState";
import type { Mode } from "../api/generated/Mode";
import type { TokenSource } from "../api/generated/TokenSource";
import { json, LOGGED_IN, renderApp, stubApi } from "../test/api";

const SETUP_REQUIRED = { state: "setup_required" } as const;

function desktopState(mode: Mode, token: TokenSource = "credential_store"): DesktopState {
  return {
    settings: {
      mode,
      gallery: "C:\\Users\\player\\Videos",
      player_log: "C:\\Users\\player\\Player.log",
      launch_at_login: true,
      recording: true,
    },
    settings_error: null,
    token,
    detected: { gallery: null, player_log: null, player_log_exists: true },
    error: null,
    failures: [],
    version: "0.3.0",
    pickup_miss: null,
    suggestions: [],
  };
}

describe("McpPage in a browser", () => {
  it("shows the address of this server and puts a new token in the Claude Code command", async () => {
    const calls = stubApi(({ url, method }) =>
      url === "/api/v1/auth/devices" && method === "POST"
        ? json(
            {
              device: {
                id: 9,
                name: "AI coach",
                created_at: "2026-12-17 10:00:00",
                last_used_at: null,
                revoked_at: null,
              },
              token: "rs_0123456789abcdef",
            },
            201,
          )
        : json([]),
    );
    const user = userEvent.setup();
    renderApp("/ai");

    expect(await screen.findByRole("heading", { name: "AI assistant" })).toBeVisible();
    expect(screen.getByLabelText("MCP address")).toHaveValue(`${window.location.origin}/mcp`);
    expect(screen.getByText(/^claude mcp add/)).toHaveTextContent(
      `claude mcp add --transport http replay-studio ${window.location.origin}/mcp --header "Authorization: Bearer <token>"`,
    );

    expect(screen.getByLabelText("Device name")).toHaveValue("AI coach");
    await user.click(screen.getByRole("button", { name: "Create a token" }));

    expect(await screen.findByLabelText("Device token")).toHaveValue("rs_0123456789abcdef");
    expect(JSON.parse(calls.find((c) => c.method === "POST")?.body ?? "{}")).toEqual({
      name: "AI coach",
    });
    expect(screen.getByText(/^claude mcp add/)).toHaveTextContent(
      `claude mcp add --transport http replay-studio ${window.location.origin}/mcp --header "Authorization: Bearer rs_0123456789abcdef"`,
    );
    await user.click(screen.getByRole("tab", { name: "Hermes" }));
    expect(screen.getByText(/^mcp_servers:/)).toHaveTextContent(
      `Authorization: "Bearer rs_0123456789abcdef"`,
    );
    await user.click(screen.getByRole("tab", { name: "Antigravity" }));
    expect(screen.getByText(/~\/\.gemini\/config\/mcp_config\.json/)).toBeVisible();
    expect(JSON.parse(screen.getByText(/^\{/).textContent)).toEqual({
      mcpServers: {
        "replay-studio": {
          url: `${window.location.origin}/mcp`,
          headers: { Authorization: "Bearer rs_0123456789abcdef" },
        },
      },
    });
    expect(screen.getByRole("link", { name: "Revoke tokens in Devices" })).toHaveAttribute(
      "href",
      "/account/devices",
    );
  });
});

describe("McpPage in the Windows app", () => {
  beforeEach(() => {
    vi.stubGlobal("__TAURI_INTERNALS__", {});
  });

  function desktopApi(state: DesktopState, auth = SETUP_REQUIRED as Parameters<typeof stubApi>[1]) {
    return stubApi(
      ({ url }) => (url === "/desktop/state" ? json(state) : json({ error: "not found" }, 404)),
      auth,
    );
  }

  it("needs no token for the all-in-one server on this PC", async () => {
    const user = userEvent.setup();
    desktopApi(desktopState({ kind: "all_in_one" }));
    renderApp("/ai");

    expect(await screen.findByLabelText("MCP address")).toHaveValue("http://127.0.0.1:17420/mcp");
    expect(screen.getByText(/^No token needed here/)).toBeVisible();
    expect(screen.getByText(/^claude mcp add/)).toHaveTextContent(
      "claude mcp add --transport http replay-studio http://127.0.0.1:17420/mcp",
    );
    expect(screen.queryByText(/Authorization/)).toBeNull();
    expect(screen.queryByRole("button", { name: "Create a token" })).toBeNull();

    await user.click(screen.getByRole("tab", { name: "Antigravity" }));
    expect(JSON.parse(screen.getByText(/^\{/).textContent)).toEqual({
      mcpServers: {
        "replay-studio": {
          url: "http://127.0.0.1:17420/mcp",
        },
      },
    });
  });

  it.each([
    ["an account exists", desktopState({ kind: "all_in_one" }), LOGGED_IN],
    [
      "REPLAY_STUDIO_TOKEN guards it",
      desktopState({ kind: "all_in_one" }, "environment"),
      SETUP_REQUIRED,
    ],
  ])("asks for a token on the local server when %s", async (_why, state, auth) => {
    desktopApi(state, auth);
    renderApp("/ai");

    expect(await screen.findByLabelText("MCP address")).toHaveValue("http://127.0.0.1:17420/mcp");
    expect(screen.getByText("http://127.0.0.1:17420/ai", { selector: "code" })).toBeVisible();
    expect(screen.queryByRole("link", { name: "http://127.0.0.1:17420/ai" })).toBeNull();
    expect(screen.getByText(/^claude mcp add/)).toHaveTextContent(
      'claude mcp add --transport http replay-studio http://127.0.0.1:17420/mcp --header "Authorization: Bearer <token>"',
    );
    expect(screen.queryByRole("button", { name: "Create a token" })).toBeNull();
  });

  it("points a remote server's token page at the server, without doubling the slash", async () => {
    desktopApi(desktopState({ kind: "remote", url: "http://homeserver:17420" }), LOGGED_IN);
    renderApp("/ai");

    expect(await screen.findByLabelText("MCP address")).toHaveValue("http://homeserver:17420/mcp");
    const nav = screen.getByRole("navigation", { name: "Main" });
    await waitFor(() => {
      expect(within(nav).getByRole("link", { name: "AI assistant" })).toHaveAttribute(
        "href",
        "/ai",
      );
    });
    expect(screen.getByText("http://homeserver:17420/ai", { selector: "code" })).toBeVisible();
    expect(screen.getByText(/^claude mcp add/)).toHaveTextContent(
      'claude mcp add --transport http replay-studio http://homeserver:17420/mcp --header "Authorization: Bearer <token>"',
    );
  });
});
