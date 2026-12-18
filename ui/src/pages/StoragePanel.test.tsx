import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it } from "vitest";
import type { StorageReport } from "../api/generated/StorageReport";
import { json, renderApp, stubApi } from "../test/api";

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
};

afterEach(() => {
  localStorage.clear();
});

describe("StoragePanel", () => {
  it("shows the usage, the defaults and what the next pass frees", async () => {
    const calls = stubApi(() => json([REPORT]));
    renderApp("/storage");

    const game = await screen.findByRole("form", { name: "Dawn of War IV" });
    expect(calls.map((c) => c.url)).toEqual(["/api/v1/auth/state", "/api/v1/storage"]);
    expect(within(game).getByText("12.4 GB")).toBeVisible();
    expect(within(game).getByText("No quota")).toBeVisible();
    expect(within(game).getByText("1 GB")).toBeVisible();
    expect(within(game).getByLabelText("Keep the whole recording for")).toHaveValue("7");
    expect(within(game).getByLabelText("Then keep only the fights until")).toHaveValue("90");
    expect(within(game).getByLabelText("Fights kept until then")).toHaveValue("medium");
    expect(within(game).getByLabelText("After that, keep")).toHaveValue("pins");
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
    const calls = stubApi(({ method }) => {
      if (method === "PUT") {
        put = true;
        return json(saved);
      }
      return json([put ? saved : REPORT]);
    });
    renderApp("/storage");
    const game = await screen.findByRole("form", { name: "Dawn of War IV" });
    const user = userEvent.setup();

    await user.clear(within(game).getByLabelText("Keep the whole recording for"));
    await user.type(within(game).getByLabelText("Keep the whole recording for"), "3");
    await user.selectOptions(within(game).getByLabelText("After that, keep"), "high");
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
    expect(within(game).getByText("The next pass frees nothing.")).toBeVisible();
    expect(within(game).getByText("50 GB")).toBeVisible();
  });

  it("refuses a second delay shorter than the first without calling the server", async () => {
    const calls = stubApi(() => json([REPORT]));
    renderApp("/storage");
    const game = await screen.findByRole("form", { name: "Dawn of War IV" });
    const user = userEvent.setup();

    await user.clear(within(game).getByLabelText("Then keep only the fights until"));
    await user.type(within(game).getByLabelText("Then keep only the fights until"), "5");
    await user.click(within(game).getByRole("button", { name: "Save" }));

    expect(within(game).getByRole("alert")).toHaveTextContent(
      "The second delay must not be shorter than the first.",
    );
    expect(calls.filter((c) => c.method === "PUT")).toEqual([]);
  });

  it("never offers to keep more later than sooner", async () => {
    stubApi(() => json([{ ...REPORT, policy: { ...REPORT.policy, late_importance: "medium" } }]));
    renderApp("/storage");
    const game = await screen.findByRole("form", { name: "Dawn of War IV" });
    const late = within(game).getByLabelText("After that, keep");
    const offered = () =>
      within(late)
        .getAllByRole("option")
        .map((o) => o.getAttribute("value"));
    expect(offered()).toEqual(["pins", "high", "medium"]);

    await userEvent.selectOptions(within(game).getByLabelText("Fights kept until then"), "high");
    expect(offered()).toEqual(["pins", "high"]);
    expect(late).toHaveValue("pins");
  });

  it("says when pinned and recent media alone exceed the quota, in French", async () => {
    localStorage.setItem("replay-studio-locale", "fr");
    stubApi(() =>
      json([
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
});
