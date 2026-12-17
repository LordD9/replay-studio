import { describe, expect, it } from "vitest";
import { en } from "../i18n/en";
import { fr } from "../i18n/fr";
import { connectionVerdict, pairingVerdict } from "./connection";

describe("connectionVerdict", () => {
  it("says what to do for each answer of the connection test", () => {
    expect(connectionVerdict({ result: "ok" }, en)).toEqual({
      ok: true,
      text: "Connected. The server accepts the token.",
    });
    expect(connectionVerdict({ result: "unauthorized" }, en)).toEqual({
      ok: false,
      text: "The server refused the token. Connect again with your username and password.",
    });
    expect(connectionVerdict({ result: "unreachable", reason: "connection refused" }, en)).toEqual({
      ok: false,
      text: "Nothing answers at this address. Check the address and that the server is on. (connection refused)",
    });
    expect(connectionVerdict({ result: "timeout", seconds: 150 }, en)).toEqual({
      ok: false,
      text: "The server did not answer within 150 seconds. If it sleeps when unused, it may still be starting: test again in a minute.",
    });
    expect(connectionVerdict({ result: "not_replay_studio", status: 404 }, en)).toEqual({
      ok: false,
      text: "Something answers at this address, but it is not a Replay Studio server (HTTP 404). Check the port and the path.",
    });
  });

  it("says why pairing created nothing while REPLAY_STUDIO_TOKEN is set", () => {
    expect(pairingVerdict({ result: "environment_override" }, fr, "fr")).toEqual({
      ok: false,
      text: "Aucun jeton créé\u00a0: ce PC utilise la variable d’environnement REPLAY_STUDIO_TOKEN, qui passerait avant. Supprimez la variable, puis relancez Replay Studio.",
    });
  });

  it("speaks the reader's language", () => {
    expect(connectionVerdict({ result: "timeout", seconds: 150 }, fr)).toEqual({
      ok: false,
      text: "Le serveur n’a pas répondu en 150 secondes. S’il se met en veille, il démarre peut-être encore\u00a0: réessayez dans une minute.",
    });
  });
});
