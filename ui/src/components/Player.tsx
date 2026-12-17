import { type ReactNode, useEffect, useRef, useState } from "react";
import type { MediaInfo } from "../api/generated/MediaInfo";
import type { StoredMatch } from "../api/generated/StoredMatch";
import { getToken } from "../api/token";
import { useI18n } from "../i18n";
import {
  chaptersAt,
  displayedBox,
  mediaUrl,
  newestChapters,
  nextChapter,
  previousChapter,
  toMatchS,
  toVideoS,
} from "../media";
import { Button, Card, Message } from "../primitives";
import { AnnotationOverlay } from "./AnnotationOverlay";
import { CoachingPanel } from "./CoachingPanel";
import { type Playback, Timeline } from "./Timeline";

const STEP_S = 5;
const DEFAULT_ASPECT = 9 / 16;

function ProcessingState({ media }: { media: MediaInfo }) {
  const { m } = useI18n();
  switch (media.state.stage) {
    case "compressed":
    case "copied":
      return null;
    case "raw":
      return (
        <Message tone="muted" role="status">
          {m.recording.raw}
        </Message>
      );
    case "cut":
      return (
        <Message tone="muted" role="status">
          {m.recording.cut}
        </Message>
      );
    case "failed":
      return (
        <Message tone="muted" role="status">
          {m.recording.failed(m.recording.stage[media.state.kept], media.state.reason)}
        </Message>
      );
  }
}

function sizeOf(video: HTMLVideoElement) {
  return {
    elementW: video.clientWidth,
    elementH: video.clientHeight,
    videoW: video.videoWidth,
    videoH: video.videoHeight,
  };
}

function isTyping(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLElement &&
    (target.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName))
  );
}

/** Video and timeline on the left, `side` on the right from a wide window, under them below. */
export function MatchLayout({ main, side }: { main: ReactNode; side: ReactNode }) {
  return (
    <div className="match-layout">
      <div className="match-main">{main}</div>
      <div className="match-side">{side}</div>
    </div>
  );
}

export function Player({ match, media }: { match: StoredMatch; media: MediaInfo }) {
  const { m } = useI18n();
  const stageRef = useRef<HTMLDivElement>(null);
  const videoRef = useRef<HTMLVideoElement>(null);
  const [videoS, setVideoS] = useState(0);
  const [size, setSize] = useState({ elementW: 0, elementH: 0, videoW: 0, videoH: 0 });

  const chapters = newestChapters(match.coaching);
  const matchS = toMatchS(videoS, media);
  const playing = chaptersAt(chapters, matchS);

  const seekVideo = (seconds: number) => {
    const video = videoRef.current;
    if (video) {
      video.currentTime = Math.max(0, seconds);
      setVideoS(video.currentTime);
    }
  };
  const seekMatch = (seconds: number) => {
    seekVideo(toVideoS(seconds, media));
  };
  const playback: Playback = { playheadS: matchS, onSeek: seekMatch };

  useEffect(() => {
    const measure = () => {
      if (videoRef.current) {
        setSize(sizeOf(videoRef.current));
      }
    };
    window.addEventListener("resize", measure);
    document.addEventListener("fullscreenchange", measure);
    return () => {
      window.removeEventListener("resize", measure);
      document.removeEventListener("fullscreenchange", measure);
    };
  }, []);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const video = videoRef.current;
      if (!video || event.ctrlKey || event.metaKey || event.altKey || isTyping(event.target)) {
        return;
      }
      const target =
        event.key === "n"
          ? nextChapter(chapters, matchS)
          : event.key === "p"
            ? previousChapter(chapters, matchS)
            : undefined;
      switch (event.key) {
        case " ":
          if (video.paused) {
            void video.play();
          } else {
            video.pause();
          }
          break;
        case "ArrowLeft":
          seekVideo(video.currentTime - STEP_S);
          break;
        case "ArrowRight":
          seekVideo(video.currentTime + STEP_S);
          break;
        case "n":
        case "p":
          if (target) {
            seekMatch(target.start_s);
          }
          break;
        default:
          return;
      }
      event.preventDefault();
    };
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
    };
  });

  const aspect = size.videoW > 0 && size.videoH > 0 ? size.videoH / size.videoW : DEFAULT_ASPECT;

  return (
    <MatchLayout
      main={
        <>
          <section className="player" aria-label={m.recording.region}>
            <div className="player-stage" ref={stageRef}>
              <video
                ref={videoRef}
                src={mediaUrl(media, getToken())}
                controls
                controlsList="nofullscreen"
                disablePictureInPicture
                preload="metadata"
                onLoadedMetadata={(event) => {
                  setSize(sizeOf(event.currentTarget));
                }}
                onTimeUpdate={(event) => {
                  setVideoS(event.currentTarget.currentTime);
                }}
                onSeeked={(event) => {
                  setVideoS(event.currentTarget.currentTime);
                }}
              />
              <AnnotationOverlay
                chapters={playing}
                box={displayedBox(size.elementW, size.elementH, size.videoW, size.videoH)}
                aspect={aspect}
              />
            </div>
            <div className="player-bar">
              <p className="player-keys">{m.recording.keys}</p>
              <Button
                variant="secondary"
                size="sm"
                onClick={() => {
                  void stageRef.current?.requestFullscreen();
                }}
              >
                {m.recording.fullscreen}
              </Button>
            </div>
            <ProcessingState media={media} />
            {playing.map((chapter) => (
              <Card
                as="aside"
                key={`${String(chapter.start_s)}-${chapter.title}`}
                tone={chapter.tone}
                className="chapter-now"
                aria-label={m.recording.chapterPlaying}
              >
                <h3>{chapter.title}</h3>
                <p>{chapter.note}</p>
              </Card>
            ))}
          </section>
          <Timeline
            durationS={match.summary.duration_s}
            markers={match.summary.markers}
            chapters={chapters}
            playback={playback}
          />
        </>
      }
      side={<CoachingPanel match={match} playback={playback} />}
    />
  );
}
