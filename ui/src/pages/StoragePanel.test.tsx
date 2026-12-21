import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it } from "vitest";
import type { GlobalStorageReport } from "../api/generated/GlobalStorageReport";
import type { StorageReport } from "../api/generated/StorageReport";
import { type Call, json, renderApp, stubApi } from "../test/api";

const REPORT: StorageReport = {
  game: "dow4",
  policy: {
    full_days: 7,
    spans_days: 90,
    spans_importance: "medium",
    late_importance: null,
    quota_bytes: null,
  },
  usage_bytes: 12_400_000_000,
  next_pass: [
    {
      sha256: "aa",
      match_id: "S1",
      action: "thin",
      reason: { rule: "age", days: 8 },
      frees_bytes: 700_000_000,
    },
    {
      sha256: "bb",
      match_id: "S0",
      action: "drop",
      reason: { rule: "quota", quota_bytes: 10_000_000_000 },
      frees_bytes: 300_000_000,
    },
  ],
  frees_bytes: 1_000_000_000,
  over_quota: false,
  uploaded_bytes: 20_000_000_000,
  recordings_bytes: 8_000_000_000,
};

const GLOBAL: GlobalStorageReport = {
  policy: { quota_bytes: null },
  usage_bytes: 15_500_000_000,
  frees_bytes: 0,
  over_quota: false,
};

const GLOBAL_URL = "/api/v1/storage/global";

/** The per-game reports and the global one, each on its own route. */
function storage(reports: StorageReport[] = [REPORT], global: GlobalStorageReport = GLOBAL) {
  return ({ url }: Call) => json(url === GLOBAL_URL ? global : reports);
}

afterEach(() => {
  localStorage.clear();
});

describe("StoragePanel", () => {
  it("shows the usage, the defaults and what the next pass frees", async () => {
    const calls = stubApi(storage());
    renderApp("/storage");

    const game = await screen.findByRole("form", { name: "Dawn of War IV" });
    expect(calls.map((c) => c.url)).toEqual(["/api/v1/auth/state", "/api/v1/storage", GLOBAL_URL]);
    expect(within(game).getByText("12.4 GB")).toBeVisible();
    expect(within(game).getByRole("heading", { name: "Next pass: frees 1 GB" })).toBeVisible();
    expect(within(game).getByLabelText("Whole video for")).toHaveValue("7");
    expect(within(game).getByLabelText("Until")).toHaveValue("90");
    expect(within(game).getByLabelText("Then keep")).toHaveValue("medium");
    expect(within(game).getByLabelText("After that")).toHaveValue("pins");
    expect(within(game).getByLabelText("Disk quota in GB")).toHaveValue("");

    const steps = within(within(game).getByRole("region", { name: "Next pass" })).getAllByRole(
      "listitem",
    );
    expect(steps.map((s) => s.textContent)).toEqual([
      "Match S1Thin8 days old700 MB",
      "Match S0Removeover the quota300 MB",
    ]);
    expect(within(game).getByRole("link", { name: "Match S1" })).toHaveAttribute(
      "href",
      "/matches/dow4/S1",
    );
  });

  it("saves the policy the player set and shows the new preview", async () => {
    const saved: StorageReport = {
      ...REPORT,
      policy: { ...REPORT.policy, full_days: 3, late_importance: "high", quota_bytes: 50e9 },
      next_pass: [],
      frees_bytes: 0,
    };
    let put = false;
    const calls = stubApi((call) => {
      if (call.method === "PUT") {
        put = true;
        return json(saved);
      }
      return storage([put ? saved : REPORT])(call);
    });
    renderApp("/storage");
    const game = await screen.findByRole("form", { name: "Dawn of War IV" });
    const user = userEvent.setup();

    await user.clear(within(game).getByLabelText("Whole video for"));
    await user.type(within(game).getByLabelText("Whole video for"), "3");
    await user.selectOptions(within(game).getByLabelText("After that"), "high");
    await user.type(within(game).getByLabelText("Disk quota in GB"), "50");
    await user.click(within(game).getByRole("button", { name: "Save" }));

    expect(await screen.findByText("Storage settings saved for Dawn of War IV.")).toBeVisible();
    const puts = calls.filter((c) => c.method === "PUT");
    expect(puts.map((c) => c.url)).toEqual(["/api/v1/storage/dow4"]);
    expect(JSON.parse(puts[0]?.body ?? "null")).toEqual({
      full_days: 3,
      spans_days: 90,
      spans_importance: "medium",
      late_importance: "high",
      quota_bytes: 50_000_000_000,
    });
    expect(within(game).getByText("Nothing to free.")).toBeVisible();
    expect(within(game).getByText("50 GB")).toBeVisible();
  });

  it("refuses a second delay shorter than the first without calling the server", async () => {
    const calls = stubApi(storage());
    renderApp("/storage");
    const game = await screen.findByRole("form", { name: "Dawn of War IV" });
    const user = userEvent.setup();

    await user.clear(within(game).getByLabelText("Until"));
    await user.type(within(game).getByLabelText("Until"), "5");
    await user.click(within(game).getByRole("button", { name: "Save" }));

    expect(within(game).getByRole("alert")).toHaveTextContent(
      "The second delay must not be shorter than the first.",
    );
    expect(calls.filter((c) => c.method === "PUT")).toEqual([]);
  });

  it("never offers to keep more later than sooner", async () => {
    stubApi(storage([{ ...REPORT, policy: { ...REPORT.policy, late_importance: "medium" } }]));
    renderApp("/storage");
    const game = await screen.findByRole("form", { name: "Dawn of War IV" });
    const late = within(game).getByLabelText("After that");
    const offered = () =>
      within(late)
        .getAllByRole("option")
        .map((o) => o.getAttribute("value"));
    expect(offered()).toEqual(["pins", "high", "medium"]);

    await userEvent.selectOptions(within(game).getByLabelText("Then keep"), "high");
    expect(offered()).toEqual(["pins", "high"]);
    expect(late).toHaveValue("pins");
  });

  it("says when pinned and recent media alone exceed the quota, in French", async () => {
    localStorage.setItem("replay-studio-locale", "fr");
    stubApi(
      storage([
        {
          ...REPORT,
          policy: { ...REPORT.policy, quota_bytes: 10e9 },
          next_pass: [],
          over_quota: true,
        },
      ]),
    );
    renderApp("/storage");
    const game = await screen.findByRole("form", { name: "Dawn of War IV" });
    expect(screen.getByRole("heading", { level: 1, name: "Médias" })).toBeVisible();
    expect(screen.getByRole("tab", { name: "Stockage" })).toHaveAttribute("aria-selected", "true");
    expect(within(game).getByText("10 Go")).toBeVisible();
    expect(within(game).getByRole("status")).toHaveTextContent(
      "Au-delà du quota même après le prochain passage.",
    );
  });

  it("shows what was uploaded, what is kept now and the share saved", async () => {
    stubApi(storage());
    renderApp("/storage");
    const game = await screen.findByRole("form", { name: "Dawn of War IV" });

    const stats = within(game)
      .getAllByRole("definition")
      .map((d) => d.textContent);
    expect(stats).toEqual(["12.4 GB", "20 GB", "8 GB", "12 GB", "60% of the upload"]);
    expect(within(game).getByText("Uploaded")).toBeVisible();
    expect(within(game).getByText("Kept now")).toBeVisible();
    expect(within(game).getByText("Saved")).toBeVisible();
  });

  it("shows nothing saved before a recording was uploaded", async () => {
    stubApi(storage([{ ...REPORT, uploaded_bytes: 0, recordings_bytes: 0 }]));
    renderApp("/storage");
    const game = await screen.findByRole("form", { name: "Dawn of War IV" });

    expect(within(game).queryByText("Uploaded")).toBeNull();
  });

  it("shows the saved bytes in French", async () => {
    localStorage.setItem("replay-studio-locale", "fr");
    stubApi(storage());
    renderApp("/storage");
    const game = await screen.findByRole("form", { name: "Dawn of War IV" });

    expect(within(game).getByText("Économisé")).toBeVisible();
    expect(within(game).getByText("12 Go")).toBeVisible();
    expect(within(game).getByText("60 % de l’envoi")).toBeVisible();
  });

  it("shows the usage of all games and no quota by default", async () => {
    stubApi(storage());
    renderApp("/storage");
    const all = await screen.findByRole("form", { name: "All games" });

    expect(within(all).getByText("15.5 GB")).toBeVisible();
    expect(within(all).getByLabelText("Disk quota for all games in GB")).toHaveValue("");
    expect(within(all).queryByRole("status")).toBeNull();
  });

  it("saves the quota of all games and shows it", async () => {
    const saved: GlobalStorageReport = { ...GLOBAL, policy: { quota_bytes: 100e9 } };
    let put = false;
    const calls = stubApi((call) => {
      if (call.method === "PUT") {
        put = true;
        return json(saved);
      }
      return storage([REPORT], put ? saved : GLOBAL)(call);
    });
    renderApp("/storage");
    const all = await screen.findByRole("form", { name: "All games" });

    await userEvent.type(within(all).getByLabelText("Disk quota for all games in GB"), "100");
    await userEvent.click(within(all).getByRole("button", { name: "Save quota" }));

    expect(await screen.findByText("Storage settings saved for all games.")).toBeVisible();
    const puts = calls.filter((c) => c.method === "PUT");
    expect(puts.map((c) => c.url)).toEqual([GLOBAL_URL]);
    expect(JSON.parse(puts[0]?.body ?? "null")).toEqual({ quota_bytes: 100_000_000_000 });
    await waitFor(() => {
      expect(
        within(all)
          .getAllByRole("definition")
          .map((d) => d.textContent),
      ).toEqual(["15.5 GB", "of 100 GB"]);
    });
  });

  it("removes the quota of all games when the field is emptied", async () => {
    const calls = stubApi(storage([REPORT], { ...GLOBAL, policy: { quota_bytes: 20e9 } }));
    renderApp("/storage");
    const all = await screen.findByRole("form", { name: "All games" });
    const quota = within(all).getByLabelText("Disk quota for all games in GB");
    expect(quota).toHaveValue("20");

    await userEvent.clear(quota);
    await userEvent.click(within(all).getByRole("button", { name: "Save quota" }));

    await waitFor(() => {
      expect(calls.filter((c) => c.method === "PUT").map((c) => c.body)).toEqual([
        JSON.stringify({ quota_bytes: null }),
      ]);
    });
  });

  it("refuses a quota that is not a positive number without calling the server", async () => {
    const calls = stubApi(storage());
    renderApp("/storage");
    const all = await screen.findByRole("form", { name: "All games" });

    await userEvent.type(within(all).getByLabelText("Disk quota for all games in GB"), "abc");
    await userEvent.click(within(all).getByRole("button", { name: "Save quota" }));

    expect(within(all).getByRole("alert")).toHaveTextContent(
      "The quota is a positive number of GB, or empty for none.",
    );
    expect(calls.filter((c) => c.method === "PUT")).toEqual([]);
  });

  it("names the global quota as the reason of a step", async () => {
    stubApi(
      storage([
        {
          ...REPORT,
          next_pass: [
            {
              sha256: "cc",
              match_id: "S2",
              action: "drop",
              reason: { rule: "global_quota", quota_bytes: 30_000_000_000 },
              frees_bytes: 300_000_000,
            },
          ],
        },
      ]),
    );
    renderApp("/storage");
    const game = await screen.findByRole("form", { name: "Dawn of War IV" });

    const steps = within(within(game).getByRole("region", { name: "Next pass" })).getAllByRole(
      "listitem",
    );
    expect(steps.map((s) => s.textContent)).toEqual(["Match S2Removeover the global quota300 MB"]);
  });

  it("says when the games stay over the global quota after the next pass, in French", async () => {
    localStorage.setItem("replay-studio-locale", "fr");
    stubApi(
      storage([REPORT], {
        policy: { quota_bytes: 10e9 },
        usage_bytes: 15_500_000_000,
        frees_bytes: 1_000_000_000,
        over_quota: true,
      }),
    );
    renderApp("/storage");
    const all = await screen.findByRole("form", { name: "Tous les jeux" });

    expect(within(all).getByText("15,5 Go")).toBeVisible();
    expect(
      within(all)
        .getAllByRole("definition")
        .map((d) => d.textContent),
    ).toEqual(["15,5\u202fGo", "sur 10\u202fGo"]);
    expect(within(all).getByRole("status")).toHaveTextContent(
      "Au-delà du quota global même après le prochain passage.",
    );
    expect(within(all).getByLabelText("Quota disque de tous les jeux en Go")).toHaveValue("10");
  });

  it("keeps the games when the server has no global quota yet", async () => {
    stubApi((call) =>
      call.url === GLOBAL_URL ? json({ error: "not found" }, 404) : json([REPORT]),
    );
    renderApp("/storage");

    expect(await screen.findByRole("form", { name: "Dawn of War IV" })).toBeVisible();
    expect(screen.queryByRole("form", { name: "All games" })).toBeNull();
  });
});
