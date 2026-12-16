import type { ConnectionTest } from "../api/generated/ConnectionTest";

export interface Verdict {
  ok: boolean;
  text: string;
}

/** What the "Test connection" button tells the player. */
export function connectionVerdict(test: ConnectionTest): Verdict {
  switch (test.result) {
    case "ok":
      return { ok: true, text: "Connected. The server accepts the token." };
    case "unauthorized":
      return {
        ok: false,
        text: "The server refused the token. Copy REPLAY_STUDIO_TOKEN from the server again.",
      };
    case "unreachable":
      return {
        ok: false,
        text: `Nothing answers at this address. Check the address and that the server is on. (${test.reason})`,
      };
    case "timeout":
      return {
        ok: false,
        text: `The server did not answer within ${String(test.seconds)} seconds. If it sleeps when unused, it may still be starting: test again in a minute.`,
      };
    case "not_replay_studio":
      return {
        ok: false,
        text: `Something answers at this address, but it is not a Replay Studio server (HTTP ${String(test.status)}). Check the port and the path.`,
      };
  }
}
