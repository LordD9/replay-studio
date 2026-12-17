import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ConnectionTest } from "../api/generated/ConnectionTest";
import type { DesktopState } from "../api/generated/DesktopState";
import type { Pairing } from "../api/generated/Pairing";
import { type Call, json, renderApp, stubApi } from "../test/api";

const FIRST_RUN: DesktopState = {
  settings: null,
  settings_error: null,
  token: "none",
  detected: {
    gallery: "C:\\Users\\player\\Videos",
    player_log: "C:\\Users\\player\\AppData\\LocalLow\\KingArt GmbH\\DawnOfWar4\\Player.log",
    player_log_exists: true,
  },
  error: null,
  failures: [],
  version: "0.3.0",
  pickup_miss: null,
  suggestions: [],
};

interface Answers {
  state?: DesktopState;
  nvidia?: boolean[];
  connection?: ConnectionTest;
  pairing?: Pairing;
}

/** Answers like the desktop app: its own `/desktop` endpoints, then the API. */
function desktopApi({ state = FIRST_RUN, nvidia = [true], connection, pairing }: Answers): Call[] {
  let nvidiaCalls = 0;
  return stubApi((call) => {
    if (call.url === "/desktop/state") {
      return json(state);
    }
    if (call.url === "/desktop/nvidia") {
      const reachable = nvidia[Math.min(nvidiaCalls, nvidia.length - 1)];
      nvidiaCalls += 1;
      return json({ reachable, url: "http://127.0.0.1:13508/mcp" });
    }
    if (call.url === "/desktop/connection-test" && connection !== undefined) {
      return json(connection);
    }
    if (call.url === "/desktop/pair" && pairing !== undefined) {
      return json(pairing);
    }
    if (call.url === "/desktop/settings") {
      const saved = JSON.parse(call.body ?? "{}") as { settings: DesktopState["settings"] };
      return json({ ...state, settings: saved.settings });
    }
    if (call.url.startsWith("/api/v1/matches")) {
      return json([]);
    }
    return json({ error: "not found" }, 404);
  });
}

describe("desktop first run", () => {
  beforeEach(() => {
    vi.stubGlobal("__TAURI_INTERNALS__", {});
  });

  it("sends a first run to the setup", async () => {
    desktopApi({});
    renderApp("/");

    expect(await screen.findByRole("heading", { name: "Welcome to Replay Studio" })).toBeVisible();
    expect(screen.getByText("Step 1 of 4: Server")).toBeVisible();
    expect(screen.getByRole("radio", { name: /On this PC/ })).toBeChecked();
    expect(screen.queryByRole("navigation", { name: "Main" })).toBeNull();
  });

  it("walks through the four steps and saves the answers", async () => {
    const calls = desktopApi({});
    renderApp("/setup");
    await screen.findByText("Step 1 of 4: Server");

    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("Step 2 of 4: Recording")).toBeVisible();
    expect(await screen.findByText("NVIDIA App is ready to record.")).toBeVisible();
    expect(screen.getByLabelText("Folder where NVIDIA App saves recordings")).toHaveValue(
      "C:\\Users\\player\\Videos",
    );

    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("Step 3 of 4: Game log")).toBeVisible();
    expect(screen.getByText("Found the game log.")).toBeVisible();

    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("Step 4 of 4: Start-up")).toBeVisible();
    expect(
      screen.getByRole("switch", { name: /Launch Replay Studio when I log in/ }),
    ).toBeChecked();

    await userEvent.click(screen.getByRole("button", { name: "Finish" }));

    expect(await screen.findByRole("heading", { name: "No matches yet" })).toBeVisible();
    expect(screen.getByText(/Play a multiplayer match of Dawn of War IV/)).toBeVisible();
    expect(screen.queryByText(/curl/)).toBeNull();
    const save = calls.find((c) => c.url === "/desktop/settings");
    expect(save?.method).toBe("PUT");
    expect(JSON.parse(save?.body ?? "null")).toEqual({
      settings: {
        mode: { kind: "all_in_one" },
        gallery: "C:\\Users\\player\\Videos",
        player_log: "C:\\Users\\player\\AppData\\LocalLow\\KingArt GmbH\\DawnOfWar4\\Player.log",
        launch_at_login: true,
        recording: true,
      },
    });
  });

  it("tests a home server with the typed token and says why it fails", async () => {
    const calls = desktopApi({ connection: { result: "unauthorized" } });
    renderApp("/setup");
    await userEvent.click(await screen.findByRole("radio", { name: /On my home server/ }));

    expect(screen.getByLabelText("Device token")).not.toBeVisible();
    await userEvent.click(screen.getByText("Advanced"));
    const test = screen.getByRole("button", { name: "Test connection" });
    expect(test).toBeDisabled();
    await userEvent.type(screen.getByLabelText("Server address"), "http://homeserver:17420");
    await userEvent.type(screen.getByLabelText("Device token"), "s3cret");
    await userEvent.click(test);

    expect(
      await screen.findByText(
        "The server refused the token. Connect again with your username and password.",
      ),
    ).toBeVisible();
    const sent = calls.find((c) => c.url === "/desktop/connection-test");
    expect(sent?.method).toBe("POST");
    expect(JSON.parse(sent?.body ?? "null")).toEqual({
      url: "http://homeserver:17420",
      token: "s3cret",
    });
  });

  it("explains a server that sleeps too long and one that is off", async () => {
    desktopApi({ connection: { result: "timeout", seconds: 150 } });
    renderApp("/setup");
    await userEvent.click(await screen.findByRole("radio", { name: /On my home server/ }));
    await userEvent.type(screen.getByLabelText("Server address"), "https://studio.example.net");
    await userEvent.click(screen.getByText("Advanced"));
    await userEvent.click(screen.getByRole("button", { name: "Test connection" }));
    expect(await screen.findByText(/did not answer within 150 seconds/)).toBeVisible();

    desktopApi({ connection: { result: "unreachable", reason: "connection refused" } });
    await userEvent.click(screen.getByRole("button", { name: "Test connection" }));
    expect(
      await screen.findByText(
        "Nothing answers at this address. Check the address and that the server is on. (connection refused)",
      ),
    ).toBeVisible();
  });

  async function signIn(username: string, password: string, device: string) {
    await userEvent.type(screen.getByLabelText("Username"), username);
    await userEvent.type(screen.getByLabelText("Password"), password);
    await userEvent.type(screen.getByLabelText("Name of this PC"), device);
  }

  it("signs in to a home server and keeps a device token for this PC", async () => {
    const calls = desktopApi({ pairing: { result: "paired", device: "Gaming PC" } });
    renderApp("/setup");
    await userEvent.click(await screen.findByRole("radio", { name: /On my home server/ }));

    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByRole("alert")).toHaveTextContent(
      "Enter the server address, like http://homeserver:17420.",
    );
    await userEvent.type(screen.getByLabelText("Server address"), "http://homeserver:17420");
    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByRole("alert")).toHaveTextContent(
      "Connect to the server first, or paste a device token under Advanced.",
    );

    const connect = screen.getByRole("button", { name: "Connect" });
    expect(connect).toBeDisabled();
    await signIn("taurine", "correct horse", "Gaming PC");
    await userEvent.click(connect);

    expect(
      await screen.findByText("Connected. This PC is “Gaming PC” on the server."),
    ).toBeVisible();
    expect(screen.queryByLabelText("Password")).toBeNull();
    expect(screen.getByRole("button", { name: "Connect again" })).toBeVisible();
    const sent = calls.find((c) => c.url === "/desktop/pair");
    expect(sent?.method).toBe("POST");
    expect(JSON.parse(sent?.body ?? "null")).toEqual({
      url: "http://homeserver:17420",
      username: "taurine",
      password: "correct horse",
      device_name: "Gaming PC",
    });
    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("Step 2 of 4: Recording")).toBeVisible();
  });

  it.each<[Pairing, string]>([
    [{ result: "wrong_credentials" }, "Wrong username or password."],
    [
      { result: "too_many_attempts", retry_after_s: 90 },
      "Too many failed attempts. Try again in 2 minutes.",
    ],
    [
      { result: "refused", error: "the device name is too long" },
      "The server refused: the device name is too long",
    ],
    [
      { result: "not_replay_studio", status: 404 },
      "Something answers at this address, but it is not a Replay Studio server (HTTP 404). Check the port and the path.",
    ],
  ])("explains a failed sign-in: %j", async (pairing, text) => {
    desktopApi({ pairing });
    renderApp("/setup");
    await userEvent.click(await screen.findByRole("radio", { name: /On my home server/ }));
    await userEvent.type(screen.getByLabelText("Server address"), "http://homeserver:17420");
    await signIn("taurine", "nope nope", "Gaming PC{Enter}");

    expect(await screen.findByText(text)).toBeVisible();
    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("Step 1 of 4: Server")).toBeVisible();
  });

  it("refuses to leave the first step without a server address", async () => {
    desktopApi({});
    renderApp("/setup");
    await userEvent.click(await screen.findByRole("radio", { name: /On my home server/ }));
    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByRole("alert")).toHaveTextContent(
      "Enter the server address, like http://homeserver:17420.",
    );
    expect(screen.getByText("Step 1 of 4: Server")).toBeVisible();
  });

  it("asks for the gallery folder on its own step when none was found", async () => {
    desktopApi({ state: { ...FIRST_RUN, detected: { ...FIRST_RUN.detected, gallery: null } } });
    renderApp("/setup");
    await userEvent.click(await screen.findByRole("button", { name: "Next" }));
    expect(screen.getByText("Step 2 of 4: Recording")).toBeVisible();

    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByRole("alert")).toHaveTextContent(
      "Choose the folder where NVIDIA App saves recordings.",
    );
    await userEvent.type(
      screen.getByLabelText("Folder where NVIDIA App saves recordings"),
      "D:\\Clips",
    );
    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("Step 3 of 4: Game log")).toBeVisible();
  });

  it("explains how to turn on NVIDIA App's MCP server, then sees it once it is on", async () => {
    desktopApi({ nvidia: [false, true] });
    renderApp("/setup");
    await userEvent.click(await screen.findByRole("button", { name: "Next" }));

    expect(await screen.findByText("NVIDIA App does not answer.")).toBeVisible();
    expect(screen.getByText("Turn on MCP server access.")).toBeVisible();
    await userEvent.click(screen.getByRole("button", { name: "Check again" }));
    expect(await screen.findByText("NVIDIA App is ready to record.")).toBeVisible();
  });

  it("says when the game log is not there yet", async () => {
    desktopApi({
      state: { ...FIRST_RUN, detected: { ...FIRST_RUN.detected, player_log_exists: false } },
    });
    renderApp("/setup");
    await userEvent.click(await screen.findByRole("button", { name: "Next" }));
    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText(/No log there yet/)).toBeVisible();
  });
});

describe("desktop settings", () => {
  beforeEach(() => {
    vi.stubGlobal("__TAURI_INTERNALS__", {});
  });

  const REMOTE: DesktopState = {
    ...FIRST_RUN,
    token: "credential_store",
    settings: {
      mode: { kind: "remote", url: "http://homeserver:17420" },
      gallery: "D:\\Clips",
      player_log: "C:\\Player.log",
      launch_at_login: false,
      recording: false,
    },
  };

  it("shows the saved settings and keeps the stored token when none is typed", async () => {
    const calls = desktopApi({ state: REMOTE });
    renderApp("/settings");

    expect(await screen.findByLabelText("Server address")).toHaveValue("http://homeserver:17420");
    expect(screen.getByLabelText("Device token")).toHaveAttribute(
      "placeholder",
      "Saved. Type to replace it.",
    );
    expect(screen.getByText("This PC is connected to the server.")).toBeVisible();
    expect(screen.queryByLabelText("Password")).toBeNull();
    expect(screen.getByRole("switch", { name: "Record my PvP matches" })).not.toBeChecked();
    await userEvent.click(screen.getByRole("button", { name: "Connect again" }));
    expect(screen.getByLabelText("Password")).toBeVisible();
    await userEvent.click(screen.getByRole("button", { name: "Save" }));

    expect(await screen.findByText("Saved.")).toBeVisible();
    const save = calls.find((c) => c.url === "/desktop/settings");
    expect(JSON.parse(save?.body ?? "null")).toEqual({ settings: REMOTE.settings });
  });

  it("shows what failed and why", async () => {
    desktopApi({
      state: {
        ...REMOTE,
        failures: [
          { part: "log_upload", error: "server answered 503 Service Unavailable: disk full" },
          { part: "recorder", error: "recording did not start: NVIDIA overlay not ready: off" },
        ],
      },
    });
    renderApp("/settings");

    await screen.findByLabelText("Server address");
    expect(screen.getAllByRole("alert").map((alert) => alert.textContent)).toEqual([
      "Uploading the match log failed, retrying on its own: server answered 503 Service Unavailable: disk full",
      "Recording failed, retrying on its own: recording did not start: NVIDIA overlay not ready: off",
    ]);
  });

  it("warns under the gallery when the last recording was not found there", async () => {
    desktopApi({
      state: {
        ...REMOTE,
        pickup_miss: { match_id: "S1", gallery: "C:\\Users\\player\\Videos", at: 1797000000 },
      },
    });
    renderApp("/settings");

    const gallery = await screen.findByText("C:\\Users\\player\\Videos", { selector: "code" });
    expect(gallery.parentElement).toHaveTextContent(
      "No video of the last match was found in C:\\Users\\player\\Videos. Check the folder NVIDIA App saves to.",
    );
  });

  it("points a refused token to the settings instead of asking for it", async () => {
    stubApi((call) =>
      call.url === "/desktop/state"
        ? json(REMOTE)
        : json({ error: "the server refused the token, change it in the settings" }, 401),
    );
    renderApp("/");
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "The server refused the token of this PC: it was revoked, or the server was reset. Connect this PC again in the settings.",
    );
    expect(screen.getByRole("link", { name: "Connect again" })).toHaveAttribute(
      "href",
      "/settings",
    );
    expect(screen.queryByLabelText("Password")).toBeNull();
  });

  const COMMAND = '[Environment]::SetEnvironmentVariable("REPLAY_STUDIO_TOKEN", $null, "User")';

  it("names REPLAY_STUDIO_TOKEN and how to remove it when the refused token comes from it", async () => {
    stubApi((call) =>
      call.url === "/desktop/state"
        ? json({ ...REMOTE, token: "environment" })
        : json({ error: "the server refused the token, change it in the settings" }, 401),
    );
    renderApp("/");
    expect(await screen.findByRole("alert")).toHaveTextContent(
      `The server refused the token of this PC. It comes from the REPLAY_STUDIO_TOKEN environment variable, which goes before the token from “Connect”. Remove it in PowerShell with ${COMMAND}, then quit Replay Studio from the tray and start it again.`,
    );
  });

  it("shows the environment token in the settings instead of a sign-in that would not be used", async () => {
    desktopApi({ state: { ...REMOTE, token: "environment" } });
    renderApp("/settings");
    expect(
      await screen.findByText(/This PC uses the REPLAY_STUDIO_TOKEN environment variable/),
    ).toHaveTextContent(
      `This PC uses the REPLAY_STUDIO_TOKEN environment variable, not a token from “Connect”. To connect from here, remove it in PowerShell with ${COMMAND}, then quit Replay Studio from the tray and start it again.`,
    );
    expect(screen.queryByText("This PC is connected to the server.")).toBeNull();
    expect(screen.queryByLabelText("Password")).toBeNull();
  });

  it("drops the refused-token message once a request with the new token succeeds", async () => {
    let refused = true;
    stubApi((call) =>
      call.url === "/desktop/state"
        ? json(REMOTE)
        : refused
          ? json({ error: "the server refused the token, change it in the settings" }, 401)
          : json([]),
    );
    renderApp("/");
    expect(await screen.findByRole("alert")).toHaveTextContent("Access refused");
    refused = false;
    await userEvent.click(screen.getByRole("link", { name: "Connect again" }));
    await userEvent.click(await screen.findByRole("link", { name: "Matches" }));
    expect(await screen.findByRole("heading", { name: "No matches yet" })).toBeVisible();
    expect(screen.queryByText("Access refused")).toBeNull();
  });
});

describe("desktop account", () => {
  beforeEach(() => {
    vi.stubGlobal("__TAURI_INTERNALS__", {});
  });

  const PAIRED: DesktopState = {
    ...FIRST_RUN,
    token: "credential_store",
    settings: {
      mode: { kind: "remote", url: "http://homeserver:17420" },
      gallery: "D:\\Clips",
      player_log: "C:\\Player.log",
      launch_at_login: true,
      recording: true,
    },
  };

  it("has the account menu without Log out, and devices without Add", async () => {
    stubApi((call) =>
      call.url === "/desktop/state"
        ? json(PAIRED)
        : call.url === "/api/v1/auth/devices"
          ? json([])
          : json([]),
    );
    renderApp("/");

    await userEvent.click(await screen.findByRole("button", { name: "taurine (account)" }));
    expect(screen.queryByRole("button", { name: "Log out" })).toBeNull();
    await userEvent.click(screen.getByRole("link", { name: "Devices" }));

    expect(
      await screen.findByText("To add a device, log in to the server from a browser."),
    ).toBeVisible();
    expect(screen.queryByLabelText("Device name")).toBeNull();
  });

  it("keeps the language in the header when the server has no account", async () => {
    stubApi((call) => (call.url === "/desktop/state" ? json(PAIRED) : json([])), {
      state: "setup_required",
    });
    renderApp("/");
    expect(await screen.findByLabelText("Language")).toHaveValue("en");
    expect(screen.queryByRole("button", { name: /Account/ })).toBeNull();
  });
});

describe("in a browser", () => {
  it("has no setup and never calls the desktop endpoints", async () => {
    const calls = stubApi(() => json([]));
    renderApp("/");
    expect(await screen.findByRole("heading", { name: "No matches yet" })).toBeVisible();
    expect(screen.queryByRole("link", { name: "Settings" })).toBeNull();
    expect(calls.map((c) => c.url)).toEqual(["/api/v1/auth/state", "/api/v1/matches?limit=200"]);
  });
});
