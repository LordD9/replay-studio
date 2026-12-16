import { useEffect, useRef, useState } from "react";
import type { MediaInfo } from "../api/generated/MediaInfo";
import type { StoredMatch } from "../api/generated/StoredMatch";
import { getToken } from "../api/token";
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
import { AnnotationOverlay } from "./AnnotationOverlay";
import { Timeline } from "./Timeline";

const STEP_S = 5;
const DEFAULT_ASPECT = 9 / 16;

function ProcessingState({ media }: { media: MediaInfo }) {
  switch (media.state.stage) {
    case "compressed":
    case "copied":
      return null;
    case "raw":
      return (
        <p className="processing muted" role="status">
          Processing the recording: converting to MP4. It plays as uploaded meanwhile, if your
          browser reads that format.
        </p>
      );
    case "cut":
      return (
        <p className="processing muted" role="status">
          Processing the recording: compressing. It already plays.
        </p>
      );
    case "failed":
      return (
        <p className="processing muted" role="status">
          Processing stopped, playing the {media.state.kept} file: {media.state.reason}
        </p>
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

export function Player({ match, media }: { match: StoredMatch; media: MediaInfo }) {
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
    <>
      <section className="player" aria-label="Recording">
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
          <ProcessingState media={media} />
          <button
            type="button"
            className="fullscreen"
            onClick={() => {
              void stageRef.current?.requestFullscreen();
            }}
          >
            Fullscreen
          </button>
        </div>
        <p className="muted keys">
          Space play or pause, arrows 5 s back or forward, N and P next or previous chapter.
        </p>
        {playing.map((chapter) => (
          <aside
            key={`${String(chapter.start_s)}-${chapter.title}`}
            className={`chapter-now tone-span-${chapter.tone}`}
            aria-label="Chapter playing"
          >
            <h3>{chapter.title}</h3>
            <p>{chapter.note}</p>
          </aside>
        ))}
      </section>
      <Timeline
        durationS={match.summary.duration_s}
        markers={match.summary.markers}
        chapters={chapters}
        playback={{ playheadS: matchS, onSeek: seekMatch }}
      />
    </>
  );
}
