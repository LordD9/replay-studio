import { type ReactNode, useEffect, useRef, useState } from "react";
import type { MediaInfo } from "../api/generated/MediaInfo";
import type { MinimapBox } from "../api/generated/MinimapBox";
import type { StoredMatch } from "../api/generated/StoredMatch";
import { usePreferences } from "../api/queries";
import { useI18n } from "../i18n";
import {
  chaptersAt,
  displayedBox,
  mediaUrl,
  newestChapters,
  nextChapter,
  pinnedSpans,
  previousChapter,
  toMatchS,
  toVideoS,
} from "../media";
import { defaultMinimap } from "../minimap";
import { Button, Disclosure, EmptyState, Message } from "../primitives";
import { AnnotationOverlay } from "./AnnotationOverlay";
import { CoachingPanel } from "./CoachingPanel";
import { MinimapOverlay, MinimapPanel } from "./MinimapCalibration";
import { PinnedMoments } from "./Pins";
import { Shots } from "./Shots";
import { type Playback, Timeline } from "./Timeline";

const STEP_S = 5;
const DEFAULT_ASPECT = 9 / 16;

function ProcessingState({ media }: { media: MediaInfo }) {
  const { m } = useI18n();
  switch (media.state.stage) {
    case "compressed":
    case "copied":
    case "dropped":
      return null;
    case "thinned":
      return (
        <Message tone="info" role="status">
          {m.thinning.thinned}
        </Message>
      );
    case "raw":
      return (
        <Message tone="info" role="status">
          {m.recording.raw}
        </Message>
      );
    case "cut":
      return (
        <Message tone="info" role="status">
          {m.recording.cut}
        </Message>
      );
    case "failed":
      return (
        <Message tone="info" role="status">
          {m.recording.failed(m.recording.stage[media.state.kept], media.state.reason)}
        </Message>
      );
  }
}

function Shortcuts() {
  const { m } = useI18n();
  return (
    <Disclosure className="player-keys" summary={m.recording.keys.title}>
      <dl>
        {m.recording.keys.list.map(([keys, action]) => (
          <div key={keys}>
            <dt>
              <kbd>{keys}</kbd>
            </dt>
            <dd>{action}</dd>
          </div>
        ))}
      </dl>
    </Disclosure>
  );
}

function Unplayable({ onRetry }: { onRetry: () => void }) {
  const { m } = useI18n();
  return (
    <div className="video-placeholder">
      <EmptyState
        icon="film"
        title={m.recording.unplayableTitle}
        action={
          <Button variant="secondary" onClick={onRetry}>
            {m.common.retry}
          </Button>
        }
      >
        <p>{m.recording.unplayable}</p>
      </EmptyState>
    </div>
  );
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
  const [unplayable, setUnplayable] = useState(false);
  const [attempt, setAttempt] = useState(0);
  const [minimap, setMinimap] = useState<MinimapBox | null>(null);
  const preferences = usePreferences();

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
  const watchMatch = (seconds: number) => {
    seekMatch(seconds);
    void videoRef.current?.play();
    stageRef.current?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  };
  const playback: Playback = { playheadS: matchS, onSeek: seekMatch, onWatch: watchMatch };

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

  const calibrate = () => {
    videoRef.current?.pause();
    setMinimap(preferences.data?.minimap ?? defaultMinimap(size.videoW, size.videoH));
  };

  const aspect = size.videoW > 0 && size.videoH > 0 ? size.videoH / size.videoW : DEFAULT_ASPECT;

  return (
    <MatchLayout
      main={
        <>
          <section className="player" aria-label={m.recording.region}>
            <ProcessingState media={media} />
            {unplayable ? (
              <Unplayable
                onRetry={() => {
                  setUnplayable(false);
                  setAttempt((n) => n + 1);
                }}
              />
            ) : (
              <div className="player-stage" ref={stageRef}>
                <video
                  key={attempt}
                  ref={videoRef}
                  onError={() => {
                    setUnplayable(true);
                  }}
                  src={mediaUrl(media)}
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
                {minimap !== null && (
                  <MinimapOverlay
                    frame={displayedBox(size.elementW, size.elementH, size.videoW, size.videoH)}
                    box={minimap}
                    onChange={setMinimap}
                  />
                )}
              </div>
            )}
            {minimap !== null && (
              <MinimapPanel
                box={minimap}
                colours={preferences.data?.minimap_colours ?? null}
                onClose={() => {
                  setMinimap(null);
                }}
              />
            )}
            <div className="player-bar">
              <Shortcuts />
              <div className="player-actions">
                <Button
                  variant="secondary"
                  size="sm"
                  disabled={unplayable || minimap !== null || preferences.data === undefined}
                  onClick={calibrate}
                >
                  {m.minimap.calibrate}
                </Button>
                <Button
                  variant="secondary"
                  size="sm"
                  disabled={unplayable}
                  onClick={() => {
                    void stageRef.current?.requestFullscreen();
                  }}
                >
                  {m.recording.fullscreen}
                </Button>
              </div>
            </div>
          </section>
          <Timeline
            game={match.summary.game}
            durationS={match.summary.duration_s}
            markers={match.summary.markers}
            chapters={chapters}
            pins={pinnedSpans(match)}
            playback={playback}
          />
          <PinnedMoments match={match} playback={playback} />
          <Shots media={match.media} />
        </>
      }
      side={<CoachingPanel match={match} playback={playback} />}
    />
  );
}
