import type { Chapter } from "./api/generated/Chapter";
import type { Game } from "./api/generated/Game";
import type { Marker } from "./api/generated/Marker";
import type { MediaInfo } from "./api/generated/MediaInfo";
import type { MediaState } from "./api/generated/MediaState";
import type { Span } from "./api/generated/Span";
import type { StoredCoaching } from "./api/generated/StoredCoaching";
import type { StoredMatch } from "./api/generated/StoredMatch";
import type { Thumbnail } from "./api/generated/Thumbnail";

/** Final recordings, compressed, copied or thinned, rank first. A dropped one has no file. */
const RANK: Record<Exclude<MediaState["stage"], "failed">, number | null> = {
  raw: 0,
  cut: 1,
  compressed: 2,
  copied: 2,
  thinned: 2,
  dropped: null,
};

function rank(media: MediaInfo): number | null {
  return RANK[media.state.stage === "failed" ? media.state.kept : media.state.stage];
}

/** The most processed recording that still has a file, the newest one on a tie. */
export function bestMedia(media: readonly MediaInfo[]): MediaInfo | undefined {
  return media.reduce<MediaInfo | undefined>((best, m) => {
    const r = rank(m);
    return r !== null && (best === undefined || r >= (rank(best) ?? 0)) ? m : best;
  }, undefined);
}

export interface Shot {
  media: string;
  thumbnail: Thumbnail;
}

/** Frames of the fights retention removed, in match order. */
export function thumbnailsOf(media: readonly MediaInfo[]): Shot[] {
  return media
    .flatMap((m) => m.thumbnails.map((thumbnail) => ({ media: m.sha256, thumbnail })))
    .sort((a, b) => a.thumbnail.match_s - b.thumbnail.match_s);
}

export function thumbnailUrl(shot: Shot): string {
  return `/api/v1/media/${encodeURIComponent(shot.media)}/thumbnails/${encodeURIComponent(shot.thumbnail.sha256)}`;
}

/** The session cookie, or the Windows app's proxy, authorises it: no `?token=`. */
export function mediaUrl(media: MediaInfo): string {
  return `/api/v1/media/${encodeURIComponent(media.sha256)}/content`;
}

/** The whole screen of the recording at a match second. The session cookie authorises it, like the video. */
export function frameUrl(game: Game, matchId: string, matchS: number): string {
  return `/api/v1/matches/${game}/${encodeURIComponent(matchId)}/frame?t=${String(matchS)}`;
}

/** A match second the thinned file no longer holds plays from the next span it holds. */
export function toVideoS(matchS: number, media: MediaInfo): number {
  if (media.kept === null) {
    return matchS + media.match_start_offset_s;
  }
  let before = 0;
  for (const span of media.kept) {
    if (matchS < span.end_s) {
      return before + Math.max(0, matchS - span.start_s);
    }
    before += span.end_s - span.start_s;
  }
  return before;
}

export function toMatchS(videoS: number, media: MediaInfo): number {
  if (media.kept === null) {
    return videoS - media.match_start_offset_s;
  }
  let before = 0;
  for (const span of media.kept) {
    const length = span.end_s - span.start_s;
    if (videoS < before + length) {
      return span.start_s + Math.max(0, videoS - before);
    }
    before += length;
  }
  return media.kept.at(-1)?.end_s ?? 0;
}

/** The spans pinned in a match, oldest first. A whole-match pin has none. */
export function pinnedSpans(match: StoredMatch): Span[] {
  return match.pins.flatMap((p) => (p.span === null ? [] : [p.span]));
}

/** Pinning with no fight under the playhead keeps this many seconds on each side of it. */
const MOMENT_S = 30;

/** What "pin this moment" keeps: the fight under the playhead, else a minute around it. */
export function momentAt(markers: readonly Marker[], matchS: number, durationS: number): Span {
  const fight = markers.find((m) => m.start_s <= matchS && matchS < m.end_s);
  if (fight) {
    return { start_s: Math.max(0, fight.start_s), end_s: Math.min(durationS, fight.end_s) };
  }
  return {
    start_s: Math.max(0, Math.min(matchS, durationS) - MOMENT_S),
    end_s: Math.min(durationS, Math.max(matchS, 0) + MOMENT_S),
  };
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
