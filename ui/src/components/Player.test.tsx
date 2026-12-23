import { fireEvent, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { MediaInfo } from "../api/generated/MediaInfo";
import { json, renderApp, stubApi } from "../test/api";
import { REVIEWED, recording } from "../test/fixtures";

async function openWith(media: MediaInfo[]) {
  stubApi(() => json({ ...REVIEWED, media }));
  const view = renderApp("/matches/dow4/S1");
  await screen.findByRole("heading", { name: "Tarsis Ultra" });
  return view;
}

function video(container: HTMLElement): HTMLVideoElement {
  const element = container.querySelector("video");
  if (!element) {
    throw new Error("no video");
  }
  return element;
}

function playAt(element: HTMLVideoElement, seconds: number) {
  element.currentTime = seconds;
  fireEvent.timeUpdate(element);
}

const COMPRESSED = recording("cc", { stage: "compressed" });

describe("Player", () => {
  it("plays the most processed recording", async () => {
    const { container } = await openWith([
      recording("aa", { stage: "raw" }),
      COMPRESSED,
      recording("bb", { stage: "cut" }),
    ]);

    expect(video(container)).toHaveAttribute("src", "/api/v1/media/cc/content");
    expect(video(container)).toHaveAttribute("controls");
    expect(screen.queryByText("No recording yet")).toBeNull();
    expect(screen.queryByRole("status")).toBeNull();
  });

  it("shows no notice for a recording kept without re-encoding", async () => {
    await openWith([recording("ff", { stage: "copied" })]);
    expect(screen.queryByRole("status")).toBeNull();
  });

  it("says the recording is still being processed", async () => {
    await openWith([recording("bb", { stage: "cut" })]);
    expect(screen.getByRole("status")).toHaveTextContent(
      "Processing the recording: compressing. It already plays.",
    );
  });

  it("says why processing stopped", async () => {
    await openWith([
      recording("dd", { stage: "failed", kept: "raw", reason: "ffmpeg not found at ffmpeg" }),
    ]);
    expect(screen.getByRole("status")).toHaveTextContent(
      "Processing stopped, playing the raw file: ffmpeg not found at ffmpeg",
    );
  });

  it("seeks to the start of a clicked fight or chapter, shifted by the video offset", async () => {
    const { container } = await openWith([{ ...COMPRESSED, match_start_offset_s: 3 }]);

    await userEvent.click(screen.getByRole("button", { name: "Play Decisive clash from 15:00" }));
    expect(video(container).currentTime).toBe(903);
    expect(screen.getByTestId("playhead")).toHaveStyle({
      left: `${String((900 / 1325) * 100)}%`,
    });

    await userEvent.click(
      screen.getByRole("button", { name: "Play Overextended on the relic from 02:05" }),
    );
    expect(video(container).currentTime).toBe(128);
  });

  it("seeks to the moment of a WoW priority, which a review saves as a chapter", async () => {
    stubApi(() =>
      json({
        summary: {
          game: "wow",
          id: "2026-08-19T20:00:50-584",
          started_at: "2026-08-19T20:00:50",
          duration_s: 2551.34,
          outcome: "loss",
          mode: "mythic_plus_10",
          map: "the_blinding_vale",
          players: [
            {
              id: "Player-1",
              team: "party",
              role: "shaman_elemental",
              is_local: true,
              is_ai: false,
            },
          ],
          markers: [],
        },
        detail: {},
        coaching: [
          {
            id: 1,
            created_at: "2026-12-04 09:30:00",
            summary: "You died to Solar Breath.",
            chapters: [
              {
                start_s: 66.335,
                end_s: 76.335,
                title: "1. Solar Breath",
                tone: "critical",
                note: "Step out of it.",
                annotations: [],
              },
              {
                start_s: 916.304,
                end_s: 926.304,
                title: "2. Idle between casts",
                tone: "info",
                note: "Keep casting.",
                annotations: [],
              },
            ],
            diagrams: [],
            wow_priorities: [],
          },
        ],
        media: [COMPRESSED],
        pins: [],
      }),
    );
    const { container } = renderApp("/matches/wow/2026-08-19T20:00:50-584");

    await userEvent.click(
      await screen.findByRole("button", { name: "Play 2. Idle between casts from 15:16" }),
    );
    expect(video(container).currentTime).toBeCloseTo(916.304);
    await userEvent.click(screen.getByRole("button", { name: "Play 1. Solar Breath from 01:06" }));
    expect(video(container).currentTime).toBeCloseTo(66.335);
  });

  it("draws a chapter's annotations only while it plays", async () => {
    const { container } = await openWith([COMPRESSED]);
    const element = video(container);

    playAt(element, 124);
    expect(screen.queryByRole("img", { name: /Drawings/ })).toBeNull();

    playAt(element, 130);
    expect(
      screen.getByRole("img", { name: "Drawings: Overextended on the relic" }),
    ).toBeInTheDocument();
    const coaching = screen.getByRole("region", { name: "Coaching" });
    const playing = () =>
      within(coaching)
        .getAllByRole("listitem")
        .filter((item) => item.getAttribute("aria-current") === "true")
        .map((item) => item.querySelector(".chapter-title")?.textContent);
    expect(playing()).toEqual(["Overextended on the relic"]);

    playAt(element, 165);
    expect(screen.queryByRole("img", { name: /Drawings/ })).toBeNull();
    expect(playing()).toEqual([]);
  });

  it("renders each shape in frame percent, text as text", async () => {
    const { container } = await openWith([COMPRESSED]);
    playAt(video(container), 130);
    const overlay = screen.getByRole("img", { name: /Drawings/ });

    expect(overlay).toHaveAttribute("viewBox", "0 0 100 56.25");
    const arrow = overlay.querySelector('[data-shape="arrow"] line');
    expect([...(arrow?.attributes ?? [])].map((a) => `${a.name}=${a.value}`)).toEqual(
      expect.arrayContaining(["x1=10", "y1=11.25", "x2=30", "y2=22.5"]),
    );
    expect(overlay.querySelector('[data-shape="arrow"] text')).toHaveTextContent("Retreat");
    const circle = overlay.querySelector('[data-shape="circle"] circle');
    expect(circle).toHaveAttribute("cx", "50");
    expect(circle).toHaveAttribute("cy", "28.125");
    expect(circle).toHaveAttribute("r", "8");
    const rect = overlay.querySelector('[data-shape="rect"] rect');
    expect(rect).toHaveAttribute("x", "60");
    expect(rect).toHaveAttribute("y", "5.625");
    expect(rect).toHaveAttribute("width", "30");
    expect(rect).toHaveAttribute("height", "11.25");
    expect(overlay.querySelector('[data-shape="rect"] text')).toHaveTextContent("Relic");
    const label = overlay.querySelector('[data-shape="label"] text');
    expect(label).toHaveTextContent("<b>not markup</b>");
    expect(label).toHaveAttribute("y", "50.625");
    expect(overlay.querySelector("b")).toBeNull();
  });

  it("follows the keyboard: space, arrows, next and previous chapter", async () => {
    const play = vi.spyOn(HTMLMediaElement.prototype, "play").mockResolvedValue();
    const { container } = await openWith([COMPRESSED]);
    const element = video(container);

    await userEvent.keyboard(" ");
    expect(play).toHaveBeenCalledOnce();

    await userEvent.keyboard("{ArrowRight}{ArrowRight}");
    expect(element.currentTime).toBe(10);
    await userEvent.keyboard("{ArrowLeft}");
    expect(element.currentTime).toBe(5);

    await userEvent.keyboard("n");
    expect(element.currentTime).toBe(125);
    await userEvent.keyboard("n");
    expect(element.currentTime).toBe(900);
    await userEvent.keyboard("p");
    expect(element.currentTime).toBe(125);
    play.mockRestore();
  });

  it("says when the video file cannot be played, and loads it again on demand", async () => {
    const { container } = await openWith([COMPRESSED]);
    fireEvent.error(video(container));

    expect(screen.getByRole("heading", { name: "The video does not play" })).toBeInTheDocument();
    expect(container.querySelector("video")).toBeNull();

    await userEvent.click(screen.getByRole("button", { name: "Try again" }));
    expect(video(container)).toHaveAttribute("src", "/api/v1/media/cc/content");
  });

  it("keeps the keyboard shortcuts behind a disclosure", async () => {
    await openWith([COMPRESSED]);
    const summary = screen.getByText("Keyboard shortcuts");
    expect(summary.closest("details")).not.toHaveAttribute("open");
    expect(summary.closest("details")).toHaveTextContent("SpacePlay or pause");
  });

  it("lists the newest review's chapters on the timeline", async () => {
    await openWith([COMPRESSED]);
    const chapters = screen.getByRole("list", { name: "Coaching chapters" });
    expect(within(chapters).getAllByRole("listitem")).toHaveLength(2);
  });
});
