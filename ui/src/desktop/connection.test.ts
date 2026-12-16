import { describe, expect, it } from "vitest";
import { connectionVerdict } from "./connection";

describe("connectionVerdict", () => {
  it("says what to do for each answer of the connection test", () => {
    expect(connectionVerdict({ result: "ok" })).toEqual({
      ok: true,
      text: "Connected. The server accepts the token.",
    });
    expect(connectionVerdict({ result: "unauthorized" })).toEqual({
      ok: false,
      text: "The server refused the token. Copy REPLAY_STUDIO_TOKEN from the server again.",
    });
    expect(connectionVerdict({ result: "unreachable", reason: "connection refused" })).toEqual({
      ok: false,
      text: "Nothing answers at this address. Check the address and that the server is on. (connection refused)",
    });
    expect(connectionVerdict({ result: "timeout", seconds: 150 })).toEqual({
      ok: false,
      text: "The server did not answer within 150 seconds. If it sleeps when unused, it may still be starting: test again in a minute.",
    });
    expect(connectionVerdict({ result: "not_replay_studio", status: 404 })).toEqual({
      ok: false,
      text: "Something answers at this address, but it is not a Replay Studio server (HTTP 404). Check the port and the path.",
    });
  });
});
