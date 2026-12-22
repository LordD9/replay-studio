import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { AgentConfig } from "../api/generated/AgentConfig";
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
      games: { dow4: "C:\\Users\\player\\Player.log" },
      launch_at_login: true,
      recording: true,
    },
    settings_error: null,
    token,
    detected: { gallery: null, logs: { dow4: { path: null, exists: true } } },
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

describe("McpPage analysis agent", () => {
  it("saves the agent without ever showing its token, then removes it", async () => {
    const stored: AgentConfig = {
      url: "http://friday:8642/v1",
      model: "hermes-agent",
      token_set: true,
    };
    const calls = stubApi(
      ({ url, method }) =>
        url === "/api/v1/agent" && method === "PUT"
          ? json(stored)
          : url === "/api/v1/agent" && method === "DELETE"
            ? new Response(null, { status: 204 })
            : json([]),
      LOGGED_IN,
      null,
    );
    const user = userEvent.setup();
    renderApp("/ai");

    expect(await screen.findByRole("heading", { name: "Review model" })).toBeVisible();
    expect(screen.queryByRole("button", { name: "Remove" })).toBeNull();
    await user.type(screen.getByLabelText("API address"), "http://friday:8642/v1");
    await user.type(screen.getByLabelText("Model"), "hermes-agent");
    await user.type(screen.getByLabelText("API key"), "sk-secret");
    expect(screen.getByLabelText("API key")).toHaveAttribute("type", "password");
    await user.click(screen.getByRole("button", { name: "Save" }));

    expect(await screen.findByText("Review model saved.")).toBeVisible();
    const put = calls.find((c) => c.method === "PUT");
    expect(JSON.parse(put?.body ?? "null")).toEqual({
      url: "http://friday:8642/v1",
      model: "hermes-agent",
      token: "sk-secret",
    });
    expect(screen.getByLabelText("API key")).toHaveValue("");
    expect(screen.getByLabelText("API key")).toHaveAttribute(
      "placeholder",
      "A key is stored. Leave empty to keep it.",
    );

    await user.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => {
      expect(calls.filter((c) => c.method === "PUT")).toHaveLength(2);
    });
    expect(JSON.parse(calls.filter((c) => c.method === "PUT")[1]?.body ?? "null")).toEqual({
      url: "http://friday:8642/v1",
      model: "hermes-agent",
    });

    await user.click(screen.getByRole("button", { name: "Remove" }));
    expect(await screen.findByText("Review model removed.")).toBeVisible();
    expect(calls.some((c) => c.method === "DELETE" && c.url === "/api/v1/agent")).toBe(true);
    expect(screen.getByLabelText("API address")).toHaveValue("");
    expect(screen.queryByRole("button", { name: "Remove" })).toBeNull();
  });

  it("shows the stored agent and says what a refused address means", async () => {
    stubApi(
      ({ url, method }) =>
        url === "/api/v1/agent" && method === "PUT"
          ? json({ error: "the agent address must be an http:// or https:// URL" }, 422)
          : json([]),
      LOGGED_IN,
      { url: "http://friday:8642/v1", model: "hermes-agent", token_set: false },
    );
    const user = userEvent.setup();
    renderApp("/ai");

    expect(await screen.findByLabelText("API address")).toHaveValue("http://friday:8642/v1");
    expect(screen.getByLabelText("API key")).toHaveAttribute("placeholder", "Optional");
    await user.clear(screen.getByLabelText("Model"));
    await user.type(screen.getByLabelText("Model"), "other");
    await user.click(screen.getByRole("button", { name: "Save" }));

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Enter an http:// or https:// address and a model.",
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
    expect(screen.queryByRole("heading", { name: "Review model" })).toBeNull();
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
