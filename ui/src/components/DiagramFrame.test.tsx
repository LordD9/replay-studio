import { fireEvent, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { StoredMatch } from "../api/generated/StoredMatch";
import { json, renderApp, stubApi } from "../test/api";
import { REVIEWED, TACTICAL, recording } from "../test/fixtures";

const AT_S = 905;

function reviewed(media: StoredMatch["media"], at_s: number | undefined): StoredMatch {
  const newest = REVIEWED.coaching[1];
  if (newest === undefined) {
    throw new Error("no review in the fixture");
  }
  const diagram = {
    kind: "tactical" as const,
    ...TACTICAL,
    ...(at_s === undefined ? {} : { at_s }),
  };
  return { ...REVIEWED, media, coaching: [{ ...newest, diagrams: [diagram] }] };
}

async function openDiagrams(match: StoredMatch) {
  stubApi(() => json(match));
  const view = renderApp("/matches/dow4/S1");
  await screen.findByRole("heading", { name: "Tarsis Ultra" });
  await userEvent.click(screen.getByRole("tab", { name: "Diagrams 1" }));
  return view;
}

const COMPRESSED = recording("cc", { stage: "compressed" });

describe("the frame above a diagram", () => {
  const play = vi.fn(() => Promise.resolve());
  const scroll = vi.fn();

  beforeEach(() => {
    play.mockClear();
    scroll.mockClear();
    vi.spyOn(HTMLMediaElement.prototype, "play").mockImplementation(play);
    Element.prototype.scrollIntoView = scroll;
  });

  it("shows the screen of the video at the diagram's time, lazily, with that time", async () => {
    await openDiagrams(reviewed([COMPRESSED], AT_S));

    const image = screen.getByRole("img", { name: "Video frame at 15:05" });
    expect(image).toHaveAttribute("src", `/api/v1/matches/dow4/S1/frame?t=${String(AT_S)}`);
    expect(image).toHaveAttribute("loading", "lazy");
    const button = screen.getByRole("button", { name: "Play the video from 15:05" });
    expect(within(button).getByText("15:05")).toBeVisible();
  });

  it("is absent from a diagram saved without a time", async () => {
    await openDiagrams(reviewed([COMPRESSED], undefined));

    expect(screen.queryByRole("img", { name: /Video frame/ })).toBeNull();
    expect(screen.getByRole("img", { name: /^Retreat from the matrix/ })).toBeInTheDocument();
  });

  it("is absent when the match has no recording", async () => {
    await openDiagrams(reviewed([], AT_S));

    expect(screen.queryByRole("img", { name: /Video frame/ })).toBeNull();
    expect(screen.queryByRole("button", { name: /Play the video from/ })).toBeNull();
  });

  it("goes away without a gap when the server has no frame for that second", async () => {
    await openDiagrams(reviewed([COMPRESSED], AT_S));

    fireEvent.error(screen.getByRole("img", { name: "Video frame at 15:05" }));

    expect(screen.queryByRole("img", { name: /Video frame/ })).toBeNull();
    expect(screen.queryByRole("button", { name: /Play the video from/ })).toBeNull();
    expect(screen.getByRole("img", { name: /^Retreat from the matrix/ })).toBeInTheDocument();
  });

  it("seeks the video to the diagram's time, shifted by the video offset, plays it and scrolls to it", async () => {
    const { container } = await openDiagrams(
      reviewed([{ ...COMPRESSED, match_start_offset_s: 3 }], AT_S),
    );

    await userEvent.click(screen.getByRole("button", { name: "Play the video from 15:05" }));

    expect(container.querySelector("video")?.currentTime).toBe(908);
    expect(play).toHaveBeenCalledOnce();
    expect(scroll).toHaveBeenCalledOnce();
  });
});
