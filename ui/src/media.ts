import type { Chapter } from "./api/generated/Chapter";
import type { MediaInfo } from "./api/generated/MediaInfo";
import type { MediaState } from "./api/generated/MediaState";
import type { StoredCoaching } from "./api/generated/StoredCoaching";

/** Final recordings, compressed or copied, rank first. */
const RANK: Record<Exclude<MediaState["stage"], "failed">, number> = {
  raw: 0,
  cut: 1,
  compressed: 2,
  copied: 2,
};

function rank(media: MediaInfo): number {
  return RANK[media.state.stage === "failed" ? media.state.kept : media.state.stage];
}

/** The most processed recording, the newest one on a tie. */
export function bestMedia(media: readonly MediaInfo[]): MediaInfo | undefined {
  return media.reduce<MediaInfo | undefined>(
    (best, m) => (best === undefined || rank(m) >= rank(best) ? m : best),
    undefined,
  );
}

export function mediaUrl(media: MediaInfo, token: string | null): string {
  const path = `/api/v1/media/${encodeURIComponent(media.sha256)}/content`;
  return token === null ? path : `${path}?${new URLSearchParams({ token }).toString()}`;
}

export function toVideoS(matchS: number, media: MediaInfo): number {
  return matchS + media.match_start_offset_s;
}

export function toMatchS(videoS: number, media: MediaInfo): number {
  return videoS - media.match_start_offset_s;
}

export function newestChapters(coaching: readonly StoredCoaching[]): Chapter[] {
  return [...(coaching.at(-1)?.chapters ?? [])].sort((a, b) => a.start_s - b.start_s);
}

export function chaptersAt(chapters: readonly Chapter[], matchS: number): Chapter[] {
  return chapters.filter((c) => c.start_s <= matchS && matchS < c.end_s);
}

/** Within this many seconds of a chapter start, "previous" goes to the chapter before it. */
const RESTART_GRACE_S = 1;

export function nextChapter(chapters: readonly Chapter[], matchS: number): Chapter | undefined {
  return chapters.find((c) => c.start_s > matchS);
}

export function previousChapter(chapters: readonly Chapter[], matchS: number): Chapter | undefined {
  return chapters.findLast((c) => c.start_s < matchS - RESTART_GRACE_S);
}

export interface Box {
  left: number;
  top: number;
  width: number;
  height: number;
}

const FULL: Box = { left: 0, top: 0, width: 100, height: 100 };

/**
 * Where a `<video>` with `object-fit: contain` draws its frame, in percent of the element.
 * The full element while either size is unknown.
 */
export function displayedBox(
  elementW: number,
  elementH: number,
  videoW: number,
  videoH: number,
): Box {
  if (elementW <= 0 || elementH <= 0 || videoW <= 0 || videoH <= 0) {
    return FULL;
  }
  const scale = Math.min(elementW / videoW, elementH / videoH);
  const width = ((videoW * scale) / elementW) * 100;
  const height = ((videoH * scale) / elementH) * 100;
  return { left: (100 - width) / 2, top: (100 - height) / 2, width, height };
}
