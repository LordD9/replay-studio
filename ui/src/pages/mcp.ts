import type { AuthState } from "../api/generated/AuthState";
import type { TokenSource } from "../api/generated/TokenSource";

/** Where the all-in-one server of the Windows app listens (`LOCAL_LISTEN` in `crates/desktop/src/app.rs`). */
export const LOCAL_SERVER = "http://127.0.0.1:17420";

/**
 * How an AI client reaches the server. `createAt` is the page that makes a token when this window
 * cannot: `null` means this very page can.
 */
export type McpTarget =
  { kind: "open"; url: string } | { kind: "token"; url: string; createAt: string | null };

const mcpUrl = (server: string) => `${server}/mcp`;
const tokenPage = (server: string) => `${server}/ai`;

export function browserTarget(origin: string): McpTarget {
  return { kind: "token", url: mcpUrl(origin), createAt: null };
}

export function remoteTarget(server: string): McpTarget {
  return { kind: "token", url: mcpUrl(server), createAt: tokenPage(server) };
}

/**
 * An all-in-one server with no account and no `REPLAY_STUDIO_TOKEN` guards nothing and only
 * listens on this PC. Once either exists, a client needs a token like it would on a server.
 */
export function localTarget(token: TokenSource, auth: AuthState): McpTarget {
  return auth.state === "setup_required" && token !== "environment"
    ? { kind: "open", url: mcpUrl(LOCAL_SERVER) }
    : remoteTarget(LOCAL_SERVER);
}

export type Client = "claude" | "hermes" | "antigravity" | "other";

/** The config of `client`; `bearer` is the token it sends, `null` for a server that asks for none. */
export function snippet(client: Client, url: string, bearer: string | null): string {
  const authorization = bearer === null ? null : `Bearer ${bearer}`;
  switch (client) {
    case "claude":
      return `claude mcp add --transport http replay-studio ${url}${
        authorization === null ? "" : ` --header "Authorization: ${authorization}"`
      }`;
    case "hermes":
      return [
        "mcp_servers:",
        "  replay-studio:",
        `    url: "${url}"`,
        ...(authorization === null
          ? []
          : ["    headers:", `      Authorization: "${authorization}"`]),
      ].join("\n");
    case "antigravity":
    case "other":
      return JSON.stringify(
        {
          mcpServers: {
            "replay-studio": {
              url,
              ...(authorization === null ? {} : { headers: { Authorization: authorization } }),
            },
          },
        },
        null,
        2,
      );
  }
}
