import { describe, expect, it } from "vitest";
import type { UploadJob } from "../api/generated/UploadJob";
import type { UploadState } from "../api/generated/UploadState";
import { formatEta, formatRate } from "../format";
import { en } from "../i18n/en";
import { fr } from "../i18n/fr";
import { fileName, uploadsLine } from "./uploads";

function job(id: string, size: number, sent: number | null, state: UploadState): UploadJob {
  return { id, game: "dow4", match_id: id, file: `C:\\Videos\\${id}.mp4`, size, sent, state };
}

describe("the tray line", () => {
  const uploading = {
    paused: false,
    jobs: [
      job("B", 13_318_858_635, 12_200_000_000, {
        state: "uploading",
        rate_bps: 11_875_000,
        eta_s: 225,
      }),
      job("A", 3_600_000_000, 3_600_000_000, { state: "done" }),
    ],
  };

  it("counts the upload, its bytes and the time left, in both languages", () => {
    expect(uploadsLine(uploading, fr, "fr")).toBe("Envoi 2/2 — 12,2 / 13,3\u202fGo — 4 min");
    expect(uploadsLine(uploading, en, "en")).toBe("Upload 2/2 — 12.2 / 13.3 GB — 4 min");
  });

  it("says why the uploads wait, or nothing when none does", () => {
    const waiting = (paused: boolean, state: UploadState) => ({
      paused,
      jobs: [job("A", 10, null, state), job("B", 10, null, state)],
    });
    expect(uploadsLine(waiting(false, { state: "waiting_for_game" }), fr, "fr")).toBe(
      "2 envois attendent la fermeture du jeu",
    );
    expect(uploadsLine(waiting(true, { state: "paused" }), en, "en")).toBe(
      "Uploads paused — 2 waiting",
    );
    expect(
      uploadsLine({ paused: false, jobs: [job("A", 10, 10, { state: "done" })] }, en, "en"),
    ).toBeNull();
  });

  it("formats rates in bits, times left like the tray, and Windows file names", () => {
    expect(formatRate(11_875_000, "en")).toBe("95 Mb/s");
    expect(formatRate(187_500, "fr")).toBe("1,5\u202fMbit/s");
    expect([45, 225, 3_900].map(formatEta)).toEqual(["45 s", "4 min", "1 h 05"]);
    expect(fileName("C:\\Users\\player\\Videos\\NVIDIA\\DoW4 2026.12.17.mp4")).toBe(
      "DoW4 2026.12.17.mp4",
    );
  });
});
