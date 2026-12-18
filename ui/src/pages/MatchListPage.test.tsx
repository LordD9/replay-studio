import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it } from "vitest";
import { json, renderApp, stubApi } from "../test/api";
import { LOSS, WIN } from "../test/fixtures";

describe("MatchListPage starting record", () => {
  afterEach(() => {
    localStorage.clear();
  });

  it("saves a starting in-game record, adds newer matches, and resets back to tracked matches", async () => {
    stubApi(({ url }) => (url.startsWith("/api/v1/matches") ? json([WIN, LOSS]) : json([])));
    const user = userEvent.setup();
    renderApp("/");

    const stats = await screen.findByRole("region", { name: "Your record" });
    expect(within(stats).getByText("50%")).toBeVisible();

    await user.click(within(stats).getByText("Starting record"));

    const winsInput = within(stats).getByLabelText("In-game wins");
    const lossesInput = within(stats).getByLabelText("In-game losses");
    await user.clear(winsInput);
    await user.type(winsInput, "10");
    await user.clear(lossesInput);
    await user.type(lossesInput, "15");
    await user.click(within(stats).getByRole("button", { name: "Save" }));

    expect(within(stats).getByText("40%")).toBeVisible();
    expect(within(stats).getByText("Over 25 matches")).toBeVisible();

    await user.click(within(stats).getByRole("button", { name: "Reset" }));
    expect(within(stats).getByText("50%")).toBeVisible();
    expect(within(stats).getAllByText("Over 2 matches")).toHaveLength(2);
  });
});
