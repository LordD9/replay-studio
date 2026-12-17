import { fireEvent, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import type { Pin } from "../api/generated/Pin";
import type { StoredMatch } from "../api/generated/StoredMatch";
import { type Call, json, renderApp, stubApi } from "../test/api";
import { REVIEWED, recording } from "../test/fixtures";

const WHOLE: Pin = { id: 1, span: null, created_at: "2026-12-17 10:00:00" };
const FIGHT: Pin = {
  id: 2,
  span: { start_s: 900, end_s: 1010 },
  created_at: "2026-12-17 10:01:00",
};

/** Serves `match` until a pin call, then `after`. */
function serve(match: StoredMatch, after: StoredMatch = match): Call[] {
  let changed = false;
  return stubApi(({ url, method }) => {
    if (url.includes("/pins")) {
      changed = true;
      return method === "DELETE" ? new Response(null, { status: 204 }) : json(WHOLE, 201);
    }
    return json(changed ? after : match);
  });
}

describe("Pins", () => {
  it("pins the whole match from the header", async () => {
    const calls = serve(REVIEWED, { ...REVIEWED, pins: [WHOLE] });
    renderApp("/matches/dow4/S1");
    const pin = await screen.findByRole("button", { name: "Pin the match" });
    expect(pin).toHaveAttribute("aria-pressed", "false");

    await userEvent.click(pin);

    expect(await screen.findByText("Match pinned. Retention keeps all of it.")).toBeVisible();
    expect(calls.find((c) => c.method === "POST")).toMatchObject({
      url: "/api/v1/matches/dow4/S1/pins",
      body: '{"span":null}',
    });
    expect(await screen.findByRole("button", { name: "Unpin the match" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
  });

  it("unpins the whole match", async () => {
    const calls = serve({ ...REVIEWED, pins: [WHOLE] }, REVIEWED);
    renderApp("/matches/dow4/S1");
    await userEvent.click(await screen.findByRole("button", { name: "Unpin the match" }));

    expect(await screen.findByRole("button", { name: "Pin the match" })).toBeVisible();
    expect(calls.find((c) => c.method === "DELETE")?.url).toBe("/api/v1/matches/dow4/S1/pins/1");
  });

  it("pins the fight under the playhead from the timeline", async () => {
    const withVideo = { ...REVIEWED, media: [recording("cc", { stage: "compressed" })] };
    const calls = serve(withVideo, { ...withVideo, pins: [FIGHT] });
    const { container } = renderApp("/matches/dow4/S1");
    await screen.findByRole("heading", { name: "Tarsis Ultra" });
    const video = container.querySelector("video");
    if (!video) {
      throw new Error("no video");
    }
    video.currentTime = 950;
    fireEvent.timeUpdate(video);

    await userEvent.click(screen.getByRole("button", { name: "Pin this moment" }));

    expect(await screen.findByText("Pinned 15:00 to 16:50. Retention keeps it.")).toBeVisible();
    expect(JSON.parse(calls.find((c) => c.method === "POST")?.body ?? "null")).toEqual({
      span: { start_s: 900, end_s: 1010 },
    });
    const pinned = await screen.findByRole("list", { name: "Pinned" });
    expect(within(pinned).getByText("15:00 to 16:50")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Unpin 15:00 to 16:50" })).toBeVisible();
  });

  it("unpins a moment from the list under the timeline", async () => {
    const calls = serve({ ...REVIEWED, pins: [FIGHT] }, REVIEWED);
    renderApp("/matches/dow4/S1");
    await userEvent.click(await screen.findByRole("button", { name: "Unpin 15:00 to 16:50" }));

    expect(await screen.findByText("Unpinned 15:00 to 16:50.")).toBeVisible();
    expect(calls.find((c) => c.method === "DELETE")?.url).toBe("/api/v1/matches/dow4/S1/pins/2");
    expect(screen.queryByRole("list", { name: "Pinned" })).toBeNull();
  });

  it("shows a frame of each removed fight once the recording is gone", async () => {
    serve({
      ...REVIEWED,
      media: [
        {
          ...recording("xx", { stage: "dropped" }),
          kept: [],
          thumbnails: [{ match_s: 330, sha256: "f2" }],
        },
      ],
    });
    renderApp("/matches/dow4/S1");

    expect(await screen.findByRole("heading", { name: "Recording removed" })).toBeVisible();
    const frame = within(screen.getByRole("region", { name: "Removed fights" })).getByRole("img", {
      name: "Frame at 05:30",
    });
    expect(frame).toHaveAttribute("src", "/api/v1/media/xx/thumbnails/f2");
  });
});
