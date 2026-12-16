import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ConnectionTest } from "../api/generated/ConnectionTest";
import type { DesktopState } from "../api/generated/DesktopState";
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
  version: "0.3.0",
};

interface Answers {
  state?: DesktopState;
  nvidia?: boolean[];
  connection?: ConnectionTest;
}

/** Answers like the desktop app: its own `/desktop` endpoints, then the API. */
function desktopApi({ state = FIRST_RUN, nvidia = [true], connection }: Answers): Call[] {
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
      screen.getByRole("checkbox", { name: /Launch Replay Studio when I log in/ }),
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

    const test = screen.getByRole("button", { name: "Test connection" });
    expect(test).toBeDisabled();
    await userEvent.type(screen.getByLabelText("Server address"), "http://homeserver:17420");
    await userEvent.type(screen.getByLabelText("Token"), "s3cret");
    await userEvent.click(test);

    expect(
      await screen.findByText(
        "The server refused the token. Copy REPLAY_STUDIO_TOKEN from the server again.",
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
    expect(screen.getByLabelText("Token")).toHaveAttribute(
      "placeholder",
      "Saved. Type to replace it.",
    );
    expect(screen.getByRole("checkbox", { name: "Record my PvP matches" })).not.toBeChecked();
    await userEvent.click(screen.getByRole("button", { name: "Save" }));

    expect(await screen.findByText("Saved.")).toBeVisible();
    const save = calls.find((c) => c.url === "/desktop/settings");
    expect(JSON.parse(save?.body ?? "null")).toEqual({ settings: REMOTE.settings });
  });

  it("points a refused token to the settings instead of asking for it", async () => {
    stubApi((call) =>
      call.url === "/desktop/state"
        ? json(REMOTE)
        : json({ error: "the server refused the token, change it in the settings" }, 401),
    );
    renderApp("/");
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "The server refused the token. Change it in the settings.",
    );
    expect(screen.getByRole("link", { name: "Change it in the settings." })).toHaveAttribute(
      "href",
      "/settings",
    );
    expect(screen.queryByLabelText("Token")).toBeNull();
  });
});

describe("in a browser", () => {
  it("has no setup and never calls the desktop endpoints", async () => {
    const calls = stubApi(() => json([]));
    renderApp("/");
    expect(await screen.findByRole("heading", { name: "No matches yet" })).toBeVisible();
    expect(screen.queryByRole("link", { name: "Settings" })).toBeNull();
    expect(calls.map((c) => c.url)).toEqual(["/api/v1/matches?limit=200"]);
  });
});
