import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ConnectionTest } from "../api/generated/ConnectionTest";
import type { DesktopState } from "../api/generated/DesktopState";
import type { Pairing } from "../api/generated/Pairing";
import type { Settings } from "../api/generated/Settings";
import {
  type Call,
  json,
  renderApp,
  serverPreferences,
  sharedPreferences,
  storedPreferences,
  stubApi,
} from "../test/api";

const FIRST_RUN: DesktopState = {
  settings: null,
  settings_error: null,
  token: "none",
  detected: {
    gallery: "C:\\Users\\player\\Videos",
    logs: {
      dow4: {
        path: "C:\\Users\\player\\AppData\\LocalLow\\KingArt GmbH\\DawnOfWar4\\Player.log",
        exists: true,
      },
      wow: { path: "C:\\Program Files (x86)\\World of Warcraft\\_retail_\\Logs", exists: true },
    },
  },
  error: null,
  failures: [],
  version: "0.3.0",
  pickup_miss: null,
  suggestions: [],
};

interface Answers {
  state?: DesktopState;
  existing?: string[];
  nvidia?: boolean[];
  connection?: ConnectionTest;
  pairing?: Pairing;
}

/** Answers like the desktop app: its own `/desktop` endpoints, then the API. */
function desktopApi({
  state = FIRST_RUN,
  existing = Object.values(state.detected.logs).flatMap((log) =>
    log.exists && log.path !== null ? [log.path] : [],
  ),
  nvidia = [true],
  connection,
  pairing,
}: Answers): Call[] {
  let nvidiaCalls = 0;
  return stubApi((call) => {
    if (call.url === "/desktop/state") {
      return json(state);
    }
    if (call.url === "/desktop/log-check") {
      const { path } = JSON.parse(call.body ?? "{}") as { path: string };
      return json({ exists: existing.includes(path) });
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

/** Leaves the step on screen, once its button is there. */
async function next() {
  await userEvent.click(await screen.findByRole("button", { name: "Next" }));
}

describe("desktop first run", () => {
  beforeEach(() => {
    vi.stubGlobal("__TAURI_INTERNALS__", {});
  });

  it("sends a first run to the setup", async () => {
    desktopApi({});
    renderApp("/");

    expect(await screen.findByRole("heading", { name: "Welcome to Replay Studio" })).toBeVisible();
    expect(screen.getByText("Step 1 of 5: Games")).toBeVisible();
    expect(screen.queryByRole("navigation", { name: "Main" })).toBeNull();
    await next();
    expect(screen.getByText("Step 2 of 5: Server")).toBeVisible();
    expect(screen.getByRole("radio", { name: /On this PC/ })).toBeChecked();
  });

  it("walks through the five steps and saves the answers", async () => {
    const calls = desktopApi({});
    renderApp("/setup");
    await screen.findByText("Step 1 of 5: Games");
    expect(screen.getByRole("checkbox", { name: /Dawn of War IV/ })).toBeChecked();
    expect(screen.getByRole("checkbox", { name: /World of Warcraft/ })).not.toBeChecked();

    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("Step 2 of 5: Server")).toBeVisible();

    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("Step 3 of 5: Recording")).toBeVisible();
    expect(await screen.findByText("NVIDIA App is ready to record.")).toBeVisible();
    expect(screen.getByLabelText("Folder where NVIDIA App saves recordings")).toHaveValue(
      "C:\\Users\\player\\Videos",
    );

    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("Step 4 of 5: Game log")).toBeVisible();
    expect(await screen.findByText("Found the game log.")).toBeVisible();
    expect(screen.queryByLabelText("Logs folder")).toBeNull();

    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("Step 5 of 5: Start-up")).toBeVisible();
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
        games: {
          dow4: "C:\\Users\\player\\AppData\\LocalLow\\KingArt GmbH\\DawnOfWar4\\Player.log",
        },
        launch_at_login: true,
        recording: true,
      },
    });
    expect(calls.map((c) => `${c.method} ${c.url}`)).not.toContain("PUT /api/v1/preferences");
  });

  it("tests a home server with the typed token and says why it fails", async () => {
    const calls = desktopApi({ connection: { result: "unauthorized" } });
    renderApp("/setup");
    await next();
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
    await next();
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
    await next();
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
    expect(screen.getByText("Step 3 of 5: Recording")).toBeVisible();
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
    await next();
    await userEvent.click(await screen.findByRole("radio", { name: /On my home server/ }));
    await userEvent.type(screen.getByLabelText("Server address"), "http://homeserver:17420");
    await signIn("taurine", "nope nope", "Gaming PC{Enter}");

    expect(await screen.findByText(text)).toBeVisible();
    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("Step 2 of 5: Server")).toBeVisible();
  });

  it("refuses to leave the server step without a server address", async () => {
    desktopApi({});
    renderApp("/setup");
    await next();
    await userEvent.click(await screen.findByRole("radio", { name: /On my home server/ }));
    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByRole("alert")).toHaveTextContent(
      "Enter the server address, like http://homeserver:17420.",
    );
    expect(screen.getByText("Step 2 of 5: Server")).toBeVisible();
  });

  it("asks for the gallery folder on its own step when none was found", async () => {
    desktopApi({ state: { ...FIRST_RUN, detected: { ...FIRST_RUN.detected, gallery: null } } });
    renderApp("/setup");
    await next();
    await next();
    expect(screen.getByText("Step 3 of 5: Recording")).toBeVisible();

    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByRole("alert")).toHaveTextContent(
      "Choose the folder where NVIDIA App saves recordings.",
    );
    await userEvent.type(
      screen.getByLabelText("Folder where NVIDIA App saves recordings"),
      "D:\\Clips",
    );
    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("Step 4 of 5: Game log")).toBeVisible();
  });

  it("explains how to turn on NVIDIA App's MCP server, then sees it once it is on", async () => {
    desktopApi({ nvidia: [false, true] });
    renderApp("/setup");
    await next();
    await next();

    expect(await screen.findByText("NVIDIA App does not answer.")).toBeVisible();
    expect(screen.getByText("Turn on MCP server access.")).toBeVisible();
    await userEvent.click(screen.getByRole("button", { name: "Check again" }));
    expect(await screen.findByText("NVIDIA App is ready to record.")).toBeVisible();
  });

  it("says when the game log is not there yet", async () => {
    desktopApi({
      state: {
        ...FIRST_RUN,
        detected: {
          ...FIRST_RUN.detected,
          logs: { dow4: { path: null, exists: false }, wow: { path: null, exists: false } },
        },
      },
    });
    renderApp("/setup");
    await next();
    await next();
    await next();
    expect(screen.getByText(/No log there yet/)).toBeVisible();
  });

  it("checks the Logs folder in the field, not the detected one", async () => {
    const chosen = "D:\\World of Warcraft\\_retail_\\Logs";
    desktopApi({
      state: {
        ...FIRST_RUN,
        detected: {
          ...FIRST_RUN.detected,
          logs: {
            dow4: FIRST_RUN.detected.logs.dow4 ?? { path: null, exists: false },
            wow: { path: null, exists: false },
          },
        },
      },
      existing: [chosen],
    });
    renderApp("/setup");
    await userEvent.click(await screen.findByRole("checkbox", { name: /World of Warcraft/ }));
    await userEvent.click(screen.getByRole("checkbox", { name: /Dawn of War IV/ }));
    await next();
    await next();
    await next();

    expect(screen.getByText(/No Logs folder found/)).toBeVisible();
    const field = screen.getByLabelText("Logs folder");
    await userEvent.clear(field);
    await userEvent.type(field, chosen);
    expect(await screen.findByText("Found the Logs folder.")).toBeVisible();
  });

  it("needs one game before it goes on", async () => {
    desktopApi({});
    renderApp("/setup");
    await userEvent.click(await screen.findByRole("checkbox", { name: /Dawn of War IV/ }));
    await userEvent.click(screen.getByRole("button", { name: "Next" }));

    expect(screen.getByRole("alert")).toHaveTextContent("Pick at least one game.");
    expect(screen.getByText("Step 1 of 5: Games")).toBeVisible();
    await userEvent.click(screen.getByRole("checkbox", { name: /World of Warcraft/ }));
    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("Step 2 of 5: Server")).toBeVisible();
  });

  it("asks for the log of each game, WoW with its default folder, and saves only enabled games", async () => {
    const calls = desktopApi({});
    renderApp("/setup");
    await userEvent.click(await screen.findByRole("checkbox", { name: /World of Warcraft/ }));
    await userEvent.click(screen.getByRole("checkbox", { name: /Dawn of War IV/ }));
    await next();
    await next();
    await next();

    expect(screen.getByText("Step 4 of 5: Game log")).toBeVisible();
    expect(screen.queryByLabelText("Player.log")).toBeNull();
    expect(screen.getByLabelText("Logs folder")).toHaveValue(
      "C:\\Program Files (x86)\\World of Warcraft\\_retail_\\Logs",
    );
    expect(await screen.findByText("Found the Logs folder.")).toBeVisible();
    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    await userEvent.click(screen.getByRole("button", { name: "Finish" }));

    await screen.findByRole("heading", { name: "No matches yet" });
    const save = calls.find((c) => c.url === "/desktop/settings");
    expect(JSON.parse(save?.body ?? "null")).toEqual({
      settings: {
        mode: { kind: "all_in_one" },
        gallery: "C:\\Users\\player\\Videos",
        games: { wow: "C:\\Program Files (x86)\\World of Warcraft\\_retail_\\Logs" },
        launch_at_login: true,
        recording: true,
      },
    });
  });

  it("adds the games chosen here to the server's and never removes one", async () => {
    desktopApi({});
    renderApp("/setup");
    await userEvent.click(await screen.findByRole("checkbox", { name: /World of Warcraft/ }));
    await userEvent.click(screen.getByRole("checkbox", { name: /Dawn of War IV/ }));
    await next();
    await next();
    await next();
    await next();
    await userEvent.click(screen.getByRole("button", { name: "Finish" }));

    await screen.findByRole("heading", { name: "No matches yet" });
    expect(JSON.parse(sharedPreferences.at(-1) ?? "null")).toMatchObject({
      games: ["dow4", "wow"],
    });
  });
});

describe("desktop settings", () => {
  beforeEach(() => {
    vi.stubGlobal("__TAURI_INTERNALS__", {});
  });

  const REMOTE_SETTINGS: Settings = {
    mode: { kind: "remote", url: "http://homeserver:17420" },
    gallery: "D:\\Clips",
    games: { dow4: "C:\\Player.log" },
    launch_at_login: false,
    recording: false,
  };
  const REMOTE: DesktopState = {
    ...FIRST_RUN,
    token: "credential_store",
    settings: REMOTE_SETTINGS,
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
    expect(screen.getByRole("switch", { name: "Record my PvP sessions" })).not.toBeChecked();
    await userEvent.click(screen.getByRole("button", { name: "Connect again" }));
    expect(screen.getByLabelText("Password")).toBeVisible();
    await userEvent.click(screen.getByRole("button", { name: "Save" }));

    expect(await screen.findByText("Saved.")).toBeVisible();
    const save = calls.find((c) => c.url === "/desktop/settings");
    expect(JSON.parse(save?.body ?? "null")).toEqual({ settings: REMOTE.settings });
  });

  it("enables a game from the settings, with its log, and shows it on the server", async () => {
    const calls = desktopApi({ state: REMOTE });
    renderApp("/settings");

    expect(await screen.findByRole("checkbox", { name: /Dawn of War IV/ })).toBeChecked();
    expect(screen.getByRole("checkbox", { name: /World of Warcraft/ })).not.toBeChecked();
    expect(screen.queryByLabelText("Logs folder")).toBeNull();
    await userEvent.click(screen.getByRole("checkbox", { name: /World of Warcraft/ }));
    expect(screen.getByLabelText("Logs folder")).toHaveValue(
      "C:\\Program Files (x86)\\World of Warcraft\\_retail_\\Logs",
    );
    await userEvent.click(screen.getByRole("button", { name: "Save" }));

    expect(await screen.findByText("Saved.")).toBeVisible();
    const save = calls.find((c) => c.url === "/desktop/settings");
    expect(JSON.parse(save?.body ?? "null")).toEqual({
      settings: {
        ...REMOTE_SETTINGS,
        games: {
          dow4: "C:\\Player.log",
          wow: "C:\\Program Files (x86)\\World of Warcraft\\_retail_\\Logs",
        },
      },
    });
    expect(storedPreferences.games).toEqual(["dow4", "wow"]);
  });

  it("turns a game off on this PC without taking it from the server", async () => {
    const calls = desktopApi({
      state: {
        ...REMOTE,
        settings: {
          ...REMOTE_SETTINGS,
          games: { dow4: "C:\\Player.log", wow: "D:\\WoW\\Logs" },
        },
      },
    });
    serverPreferences({ games: ["dow4", "wow"] });
    renderApp("/settings");

    await userEvent.click(await screen.findByRole("checkbox", { name: /World of Warcraft/ }));
    await userEvent.click(screen.getByRole("button", { name: "Save" }));

    expect(await screen.findByText("Saved.")).toBeVisible();
    const save = calls.find((c) => c.url === "/desktop/settings");
    expect(
      (JSON.parse(save?.body ?? "null") as { settings: { games: object } }).settings.games,
    ).toEqual({ dow4: "C:\\Player.log" });
    expect(storedPreferences.games).toEqual(["dow4", "wow"]);
  });

  it("keeps one game on: the settings refuse to save none", async () => {
    desktopApi({ state: REMOTE });
    renderApp("/settings");
    await userEvent.click(await screen.findByRole("checkbox", { name: /Dawn of War IV/ }));
    await userEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(await screen.findByText("Pick at least one game.")).toBeVisible();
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
      "Uploading the game log failed, retrying on its own: server answered 503 Service Unavailable: disk full",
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
      "No video of the last replay was found in C:\\Users\\player\\Videos. Check the folder NVIDIA App saves to.",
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
    await userEvent.click(await screen.findByRole("link", { name: "Replays" }));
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
      games: { dow4: "C:\\Player.log" },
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
