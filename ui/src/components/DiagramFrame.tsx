import { useState } from "react";
import type { Game } from "../api/generated/Game";
import { formatDuration } from "../format";
import { useI18n } from "../i18n";
import { frameUrl } from "../media";
import { Num, Pressable } from "../primitives";

/**
 * The screen of the video at the instant a diagram depicts. Tapping it plays the video from there. It
 * leaves no gap when the server has no frame for that second.
 */
export function DiagramFrame({
  game,
  matchId,
  atS,
  onWatch,
}: {
  game: Game;
  matchId: string;
  atS: number;
  onWatch: (matchS: number) => void;
}) {
  const { m } = useI18n();
  const [missing, setMissing] = useState(false);
  if (missing) {
    return null;
  }
  const at = formatDuration(atS);
  return (
    <Pressable
      className="diagram-frame"
      aria-label={m.coaching.diagram.watch(at)}
      onClick={() => {
        onWatch(atS);
      }}
    >
      <img
        src={frameUrl(game, matchId, atS)}
        alt={m.coaching.diagram.frame(at)}
        loading="lazy"
        onError={() => {
          setMissing(true);
        }}
      />
      <Num className="diagram-frame-time">{at}</Num>
    </Pressable>
  );
}
