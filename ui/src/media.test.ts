import { describe, expect, it } from "vitest";
import type { MediaInfo } from "./api/generated/MediaInfo";
import {
  bestMedia,
  displayedBox,
  mediaUrl,
  momentAt,
  nextChapter,
  previousChapter,
  thumbnailsOf,
  thumbnailUrl,
  toMatchS,
  toVideoS,
} from "./media";
import { REVIEWED, recording } from "./test/fixtures";

const raw = recording("aa", { stage: "raw" });
const cut = recording("bb", { stage: "cut" });
const compressed = recording("cc", { stage: "compressed" });
const failedCut = recording("dd", { stage: "failed", kept: "cut", reason: "ffmpeg not found" });

describe("bestMedia", () => {
  it("prefers compressed, then cut, then raw", () => {
    expect(bestMedia([raw, compressed, cut])?.sha256).toBe("cc");
    expect(bestMedia([raw, cut])?.sha256).toBe("bb");
    expect(bestMedia([raw])?.sha256).toBe("aa");
  });

  it("ranks a failed recording by the file it kept", () => {
    expect(bestMedia([raw, failedCut])?.sha256).toBe("dd");
    expect(bestMedia([failedCut, compressed])?.sha256).toBe("cc");
  });

  it("ranks a copied recording as final, like a compressed one", () => {
    const copied = recording("ff", { stage: "copied" });
    expect(bestMedia([copied, cut])?.sha256).toBe("ff");
    expect(bestMedia([compressed, copied])?.sha256).toBe("ff");
  });

  it("takes the newest of equal recordings", () => {
    expect(bestMedia([cut, recording("ee", { stage: "cut" })])?.sha256).toBe("ee");
  });

  it("has nothing to play without media", () => {
    expect(bestMedia([])).toBeUndefined();
  });
});

describe("mediaUrl", () => {
  it("carries no token, the cookie or the app's proxy authorises it", () => {
    expect(mediaUrl(compressed)).toBe("/api/v1/media/cc/content");
  });
});

describe("time mapping", () => {
  const offset: MediaInfo = { ...compressed, match_start_offset_s: 12.5 };

  it("plays match second t at video second t + match_start_offset_s", () => {
    expect(toVideoS(0, offset)).toBe(12.5);
    expect(toVideoS(125, offset)).toBe(137.5);
    expect(toMatchS(137.5, offset)).toBe(125);
    expect(toVideoS(125, compressed)).toBe(125);
  });
});

describe("retention", () => {
  const thinned: MediaInfo = {
    ...recording("tt", { stage: "thinned" }),
    duration_s: 90,
    kept: [
      { start_s: 300, end_s: 360 },
      { start_s: 900, end_s: 930 },
    ],
    thumbnails: [{ match_s: 600, sha256: "f1" }],
  };
  const dropped: MediaInfo = {
    ...recording("xx", { stage: "dropped" }),
    kept: [],
    thumbnails: [
      { match_s: 950, sha256: "f3" },
      { match_s: 330, sha256: "f2" },
    ],
  };

  it("plays a thinned recording, never a dropped one", () => {
    expect(bestMedia([raw, thinned])?.sha256).toBe("tt");
    expect(bestMedia([thinned, dropped])?.sha256).toBe("tt");
    expect(bestMedia([dropped])).toBeUndefined();
  });

  it("maps match seconds onto the spans a thinned file holds, back to back", () => {
    expect(toVideoS(300, thinned)).toBe(0);
    expect(toVideoS(330, thinned)).toBe(30);
    expect(toVideoS(910, thinned)).toBe(70);
    expect(toMatchS(30, thinned)).toBe(330);
    expect(toMatchS(70, thinned)).toBe(910);
    expect(toMatchS(90, thinned)).toBe(930);
  });

  it("plays a removed second from the next span kept", () => {
    expect(toVideoS(100, thinned)).toBe(0);
    expect(toVideoS(600, thinned)).toBe(60);
    expect(toVideoS(1200, thinned)).toBe(90);
  });

  it("lists the frames of removed fights in match order", () => {
    expect(thumbnailsOf([thinned, dropped]).map(thumbnailUrl)).toEqual([
      "/api/v1/media/xx/thumbnails/f2",
      "/api/v1/media/tt/thumbnails/f1",
      "/api/v1/media/xx/thumbnails/f3",
    ]);
  });
});

describe("momentAt", () => {
  const markers = REVIEWED.summary.markers;

  it("pins the fight under the playhead", () => {
    expect(momentAt(markers, 950, 1325)).toEqual({ start_s: 900, end_s: 1010 });
  });

  it("pins a minute around the playhead outside a fight, inside the match", () => {
    expect(momentAt(markers, 600, 1325)).toEqual({ start_s: 570, end_s: 630 });
    expect(momentAt(markers, 10, 1325)).toEqual({ start_s: 0, end_s: 40 });
    expect(momentAt(markers, 1320, 1325)).toEqual({ start_s: 1290, end_s: 1325 });
  });
});

describe("chapter navigation", () => {
  const chapters = REVIEWED.coaching[1]?.chapters ?? [];

  it("finds the next chapter start after the playhead", () => {
    expect(nextChapter(chapters, 0)?.start_s).toBe(125);
    expect(nextChapter(chapters, 125)?.start_s).toBe(900);
    expect(nextChapter(chapters, 900)).toBeUndefined();
  });

  it("goes back to the start of the current chapter, or the one before near its start", () => {
    expect(previousChapter(chapters, 950)?.start_s).toBe(900);
    expect(previousChapter(chapters, 900.5)?.start_s).toBe(125);
    expect(previousChapter(chapters, 125)).toBeUndefined();
  });
});

describe("displayedBox", () => {
  it("letterboxes a wide video in a tall element", () => {
    expect(displayedBox(800, 800, 1920, 1080)).toEqual({
      left: 0,
      top: 21.875,
      width: 100,
      height: 56.25,
    });
  });

  it("pillarboxes a 4:3 video in a 16:9 element", () => {
    expect(displayedBox(1600, 900, 1440, 1080)).toEqual({
      left: 12.5,
      top: 0,
      width: 75,
      height: 100,
    });
  });

  it("covers the element until the video size is known", () => {
    expect(displayedBox(800, 450, 0, 0)).toEqual({ left: 0, top: 0, width: 100, height: 100 });
  });
});
