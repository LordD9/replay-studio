import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AuthState } from "../api/generated/AuthState";
import type { Device } from "../api/generated/Device";
import { ADMIN, json, renderApp, stubApi } from "../test/api";
import { REVIEWED, WIN } from "../test/fixtures";

const LOGGED_OUT: AuthState = { state: "logged_out" };
const SETUP: AuthState = { state: "setup_required" };
const REFUSED = { error: "log in, or send a valid bearer token" };

function tooMany(seconds: number): Response {
  return new Response(
    JSON.stringify({ error: `too many failed attempts, try again in ${String(seconds)} s` }),
    {
      status: 429,
      headers: { "Content-Type": "application/json", "Retry-After": String(seconds) },
    },
  );
}

function body(calls: { url: string; body: string | null }[], url: string): unknown {
  return JSON.parse(calls.find((c) => c.url === url && c.body !== null)?.body ?? "null");
}

afterEach(() => {
  vi.restoreAllMocks();
});

describe("login", () => {
  it("sends a logged out browser to the login page and back to the page it asked for", async () => {
    const calls = stubApi(
      ({ url }) => (url === "/api/v1/auth/login" ? json(ADMIN) : json(REVIEWED)),
      LOGGED_OUT,
    );
    renderApp("/matches/dow4/S1");

    expect(await screen.findByRole("heading", { name: "Log in" })).toBeVisible();
    expect(screen.queryByRole("navigation", { name: "Main" })).toBeNull();
    await userEvent.type(screen.getByLabelText("Username"), " taurine ");
    await userEvent.type(screen.getByLabelText("Password"), "correct horse{Enter}");

    expect(await screen.findByRole("heading", { name: "Tarsis Ultra" })).toBeVisible();
    expect(screen.getByRole("button", { name: "taurine (account)" })).toBeVisible();
    expect(body(calls, "/api/v1/auth/login")).toEqual({
      username: "taurine",
      password: "correct horse",
    });
    expect(calls.map((c) => c.url)).toContain("/api/v1/matches/dow4/S1");
  });

  it("says when the username or password is wrong, and empties the password", async () => {
    stubApi(() => json({ error: "wrong username or password" }, 401), LOGGED_OUT);
    renderApp("/login");

    await userEvent.type(await screen.findByLabelText("Username"), "taurine");
    await userEvent.type(screen.getByLabelText("Password"), "nope nope");
    await userEvent.click(screen.getByRole("button", { name: "Log in" }));

    expect(await screen.findByRole("alert")).toHaveTextContent("Wrong username or password.");
    expect(screen.getByLabelText("Password")).toHaveValue("");
  });

  it("says how long to wait after too many attempts", async () => {
    stubApi(() => tooMany(841), LOGGED_OUT);
    renderApp("/login");

    await userEvent.type(await screen.findByLabelText("Username"), "taurine");
    await userEvent.type(screen.getByLabelText("Password"), "nope nope{Enter}");

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Too many failed attempts. Try again in 15 minutes.",
    );
  });

  it("asks for a username before calling the server", async () => {
    const calls = stubApi(() => json(ADMIN), LOGGED_OUT);
    renderApp("/login");

    await userEvent.click(await screen.findByRole("button", { name: "Log in" }));

    expect(screen.getByRole("alert")).toHaveTextContent("Enter a username.");
    expect(calls.map((c) => c.url)).toEqual(["/api/v1/auth/state"]);
  });

  it("speaks French", async () => {
    vi.spyOn(Navigator.prototype, "languages", "get").mockReturnValue(["fr-FR"]);
    stubApi(() => tooMany(42), LOGGED_OUT);
    renderApp("/");

    expect(await screen.findByRole("heading", { name: "Connexion" })).toBeVisible();
    await userEvent.type(screen.getByLabelText("Nom d’utilisateur"), "taurine");
    await userEvent.type(screen.getByLabelText("Mot de passe"), "nope nope");
    await userEvent.click(screen.getByRole("button", { name: "Se connecter" }));

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Trop d’essais manqués. Réessayez dans 42 secondes.",
    );
  });

  it("shows the error when the server cannot say who is logged in", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(() => Promise.resolve(json({ error: "storage error" }, 500))),
    );
    renderApp("/");
    expect(await screen.findByRole("alert")).toHaveTextContent("storage error");
    expect(screen.getByRole("button", { name: "Try again" })).toBeVisible();
  });
});

describe("first run", () => {
  function server(answer: (url: string) => Response | undefined = () => undefined) {
    return stubApi(({ url }) => {
      const answered = answer(url);
      if (answered !== undefined) {
        return answered;
      }
      if (url === "/api/v1/auth/setup") {
        return json(ADMIN, 201);
      }
      return url.startsWith("/api/v1/matches") ? json(REFUSED, 401) : json([]);
    }, SETUP);
  }

  async function fill(password: string, confirm: string) {
    await userEvent.type(await screen.findByLabelText("Server token"), "bootstrap-secret");
    await userEvent.type(screen.getByLabelText("Username"), "taurine");
    await userEvent.type(screen.getByLabelText("Password"), password);
    await userEvent.type(screen.getByLabelText("Confirm the password"), confirm);
  }

  it("asks for the admin account once the server refuses, then logs it in", async () => {
    let created = false;
    const calls = server((url) => {
      if (url === "/api/v1/auth/setup") {
        created = true;
        return json(ADMIN, 201);
      }
      return created && url.startsWith("/api/v1/matches") ? json([WIN]) : undefined;
    });
    renderApp("/");

    expect(await screen.findByRole("heading", { name: "Create the admin account" })).toBeVisible();
    await fill("Abcdefgh12!", "Abcdefgh12!");
    await userEvent.click(screen.getByRole("button", { name: "Create the account" }));

    expect(await screen.findByText("Tarsis Ultra")).toBeVisible();
    const setup = calls.find((c) => c.url === "/api/v1/auth/setup");
    expect(setup?.authorization).toBe("Bearer bootstrap-secret");
    expect(body(calls, "/api/v1/auth/setup")).toEqual({
      username: "taurine",
      password: "Abcdefgh12!",
    });
    expect(screen.getByRole("button", { name: "taurine (account)" })).toBeVisible();
  });

  it("rates the password as it is typed", async () => {
    server();
    renderApp("/setup");
    const password = await screen.findByLabelText("Password");

    expect(password).toHaveAccessibleDescription("At least 8 characters.");
    await userEvent.type(password, "abcdefgh");
    expect(password).toHaveAccessibleDescription(
      "Weak. Make it longer, or mix capitals, digits and symbols.",
    );
    await userEvent.type(password, "A1");
    expect(password).toHaveAccessibleDescription("Fair. A few more characters make it strong.");
    await userEvent.type(password, "!");
    expect(password).toHaveAccessibleDescription("Strong.");
  });

  it("checks the two passwords and their length before calling the server", async () => {
    const calls = server();
    renderApp("/setup");

    await fill("short", "short");
    await userEvent.click(screen.getByRole("button", { name: "Create the account" }));
    expect(screen.getByRole("alert")).toHaveTextContent(
      "The password needs at least 8 characters.",
    );

    await userEvent.type(screen.getByLabelText("Password"), "-long");
    await userEvent.click(screen.getByRole("button", { name: "Create the account" }));
    expect(screen.getByRole("alert")).toHaveTextContent("The two passwords differ.");
    expect(calls.some((c) => c.url === "/api/v1/auth/setup")).toBe(false);
  });

  it.each([
    [401, "The server refused this token. Copy REPLAY_STUDIO_TOKEN from the server again."],
    [
      403,
      "This server has no REPLAY_STUDIO_TOKEN. Set it, restart the server, then come back here.",
    ],
    [409, "An account already exists on this server."],
  ])("explains a %i", async (status, text) => {
    server((url) => (url === "/api/v1/auth/setup" ? json({ error: "x" }, status) : undefined));
    renderApp("/setup");

    await fill("Abcdefgh12!", "Abcdefgh12!");
    await userEvent.click(screen.getByRole("button", { name: "Create the account" }));

    expect(await screen.findByRole("alert")).toHaveTextContent(text);
    expect(screen.queryByRole("button", { name: "Log in instead" }) !== null).toBe(status === 409);
  });
});

describe("account menu", () => {
  it("opens from the keyboard, closes on Escape and leads to the account pages", async () => {
    stubApi(() => json([WIN]));
    renderApp("/");
    const toggle = await screen.findByRole("button", { name: "taurine (account)" });

    toggle.focus();
    await userEvent.keyboard("{Enter}");
    expect(toggle).toHaveAttribute("aria-expanded", "true");
    expect(screen.getByText("Signed in as")).toBeVisible();
    await userEvent.keyboard("{Escape}");
    expect(toggle).toHaveAttribute("aria-expanded", "false");
    expect(toggle).toHaveFocus();

    await userEvent.click(toggle);
    await userEvent.click(screen.getByRole("link", { name: "Change password" }));
    expect(screen.getByRole("heading", { name: "Change password" })).toBeVisible();
    expect(toggle).toHaveAttribute("aria-expanded", "false");
  });

  it("logs out and lands on the login page", async () => {
    const calls = stubApi(({ url }) =>
      url === "/api/v1/auth/logout" ? new Response(null, { status: 204 }) : json([WIN]),
    );
    renderApp("/");

    await userEvent.click(await screen.findByRole("button", { name: "taurine (account)" }));
    await userEvent.click(screen.getByRole("button", { name: "Log out" }));

    expect(await screen.findByRole("heading", { name: "Log in" })).toBeVisible();
    expect(calls.find((c) => c.url === "/api/v1/auth/logout")?.method).toBe("POST");
    expect(screen.queryByText("Tarsis Ultra")).toBeNull();
    expect(screen.queryByText(/Your session ended/)).toBeNull();
  });

  it("says why when the server ends the session while browsing", async () => {
    stubApi(() => json({ error: "not logged in" }, 401));
    renderApp("/");

    expect(await screen.findByRole("heading", { name: "Log in" })).toBeVisible();
    expect(screen.getByRole("status")).toHaveTextContent(
      "Your session ended. Log in again to pick up where you were.",
    );
  });

  it("keeps the reset command behind Need help", async () => {
    stubApi(() => json(null), LOGGED_OUT);
    renderApp("/login");

    const help = await screen.findByText("Need help?");
    expect(help.closest("details")).not.toHaveAttribute("open");
    expect(help.closest("details")).toHaveTextContent(
      "docker compose exec replay-studio replay-studio reset-password --data-dir /data <username>",
    );
  });
});

describe("change password", () => {
  function server(answer: Response) {
    return stubApi(({ url }) => (url === "/api/v1/auth/password" ? answer : json([])));
  }

  async function submit(current: string, password: string, confirm: string) {
    await userEvent.type(await screen.findByLabelText("Current password"), current);
    await userEvent.type(screen.getByLabelText("New password"), password);
    await userEvent.type(screen.getByLabelText("Confirm the password"), confirm);
    await userEvent.click(screen.getByRole("button", { name: "Change password" }));
  }

  it("sends both passwords and confirms", async () => {
    const calls = server(new Response(null, { status: 204 }));
    renderApp("/account/password");

    await submit("old password", "Abcdefgh12!", "Abcdefgh12!");

    expect(await screen.findByText("Password changed.")).toBeVisible();
    expect(body(calls, "/api/v1/auth/password")).toEqual({
      current_password: "old password",
      new_password: "Abcdefgh12!",
    });
    expect(screen.getByLabelText("Current password")).toHaveValue("");
  });

  it("says when the current password is wrong", async () => {
    server(json({ error: "wrong username or password" }, 401));
    renderApp("/account/password");
    await submit("not it", "Abcdefgh12!", "Abcdefgh12!");
    expect(await screen.findByRole("alert")).toHaveTextContent("The current password is wrong.");
  });

  it("refuses two different new passwords", async () => {
    const calls = server(new Response(null, { status: 204 }));
    renderApp("/account/password");
    await submit("old password", "Abcdefgh12!", "Abcdefgh12?");
    expect(screen.getByRole("alert")).toHaveTextContent("The two passwords differ.");
    expect(calls.some((c) => c.url === "/api/v1/auth/password")).toBe(false);
  });
});

const PC: Device = {
  id: 3,
  name: "Gaming PC",
  created_at: "2026-12-01 09:00:00",
  last_used_at: "2026-12-16 21:30:00",
  revoked_at: null,
};
const SCRIPT: Device = {
  id: 4,
  name: "Upload script",
  created_at: "2026-12-02 10:00:00",
  last_used_at: null,
  revoked_at: null,
};
const OLD: Device = {
  id: 1,
  name: "Old laptop",
  created_at: "2026-11-01 08:00:00",
  last_used_at: "2026-11-02 08:00:00",
  revoked_at: "2026-11-20 12:00:00",
};

describe("devices", () => {
  function server(devices: Device[]) {
    let list = devices;
    return stubApi(({ url, method, body: sent }) => {
      if (url === "/api/v1/auth/devices" && method === "POST") {
        const { name } = JSON.parse(sent ?? "{}") as { name: string };
        const device = { ...SCRIPT, id: 9, name, created_at: "2026-12-17 10:00:00" };
        list = [...list, device];
        return json({ device, token: "rs_0123456789abcdef" }, 201);
      }
      if (url.startsWith("/api/v1/auth/devices/") && method === "DELETE") {
        list = list.map((d) =>
          url.endsWith(`/${String(d.id)}`) ? { ...d, revoked_at: "2026-12-17 11:00:00" } : d,
        );
        return new Response(null, { status: 204 });
      }
      return json(list);
    });
  }

  it("lists the active devices with their dates, and the revoked ones apart", async () => {
    server([OLD, PC, SCRIPT]);
    renderApp("/account/devices");

    const [active, revoked] = await screen.findAllByRole("list");
    const rows = within(active ?? document.body).getAllByRole("listitem");
    expect(rows.map((row) => row.textContent)).toEqual([
      expect.stringContaining(
        "Gaming PCCreated Dec 1, 2026, 9:00 AMLast used Dec 16, 2026, 9:30 PM",
      ),
      expect.stringContaining("Upload scriptCreated Dec 2, 2026, 10:00 AMNever used"),
    ]);
    expect(screen.getByRole("heading", { name: "Revoked" })).toBeVisible();
    expect(revoked).toHaveTextContent("Old laptop RevokedRevoked Nov 20, 2026, 12:00 PM");
    expect(within(revoked ?? document.body).queryByRole("button")).toBeNull();
  });

  it("asks before revoking, and Cancel gives the focus back", async () => {
    const calls = server([PC]);
    renderApp("/account/devices");

    await userEvent.click(await screen.findByRole("button", { name: "Revoke Gaming PC" }));
    expect(
      screen.getByText(
        "Revoke Gaming PC? Its token stops working at once: it can no longer send replays until you add it again. Replays it already sent stay.",
      ),
    ).toBeVisible();
    expect(screen.getByRole("button", { name: "Cancel" })).toHaveFocus();
    await userEvent.keyboard("{Enter}");
    expect(screen.getByRole("button", { name: "Revoke Gaming PC" })).toHaveFocus();
    expect(calls.some((c) => c.method === "DELETE")).toBe(false);

    await userEvent.click(screen.getByRole("button", { name: "Revoke Gaming PC" }));
    await userEvent.click(screen.getByRole("button", { name: "Revoke the token" }));

    expect(await screen.findByText("Gaming PC revoked.")).toBeVisible();
    expect(calls.find((c) => c.method === "DELETE")?.url).toBe("/api/v1/auth/devices/3");
    expect(await screen.findByRole("heading", { name: "No device yet" })).toBeVisible();
  });

  it("shows a new token once, with a copy button", async () => {
    const user = userEvent.setup();
    const calls = server([]);
    renderApp("/account/devices");

    expect(await screen.findByRole("heading", { name: "No device yet" })).toBeVisible();
    await user.click(screen.getByRole("button", { name: "Add a device" }));
    expect(screen.getByRole("alert")).toHaveTextContent("Enter a name for the device.");
    expect(calls.some((c) => c.method === "POST")).toBe(false);
    await user.type(screen.getByLabelText("Device name"), "Upload script{Enter}");

    expect(await screen.findByRole("heading", { name: "Token for Upload script" })).toHaveFocus();
    expect(screen.getByText("Copy it now. It will not be shown again.")).toBeVisible();
    expect(screen.getByLabelText("Device token")).toHaveValue("rs_0123456789abcdef");
    await user.click(screen.getByRole("button", { name: "Copy" }));
    expect(await navigator.clipboard.readText()).toBe("rs_0123456789abcdef");
    expect(await screen.findByText("Token copied.")).toBeVisible();
    expect(body(calls, "/api/v1/auth/devices")).toEqual({ name: "Upload script" });
    await waitFor(() => {
      expect(screen.getAllByRole("listitem")).toHaveLength(1);
    });

    await user.click(screen.getByRole("button", { name: "Done" }));
    expect(screen.queryByDisplayValue("rs_0123456789abcdef")).toBeNull();
    expect(screen.getByLabelText("Device name")).toBeVisible();
  });

  it("shows the server error with a way to try again", async () => {
    stubApi(() => json({ error: "storage error" }, 500));
    renderApp("/account/devices");
    expect(await screen.findByRole("alert")).toHaveTextContent("storage error");
    expect(screen.getByRole("button", { name: "Try again" })).toBeVisible();
  });
});
