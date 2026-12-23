import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { addPin, removePin } from "../api/client";
import type { Pin } from "../api/generated/Pin";
import type { Span } from "../api/generated/Span";
import type { StoredMatch } from "../api/generated/StoredMatch";
import { matchKey } from "../api/queries";
import { failureText } from "../auth/failure";
import { formatDuration } from "../format";
import { useI18n, useItem } from "../i18n";
import { momentAt } from "../media";
import { Button, Num, Pressable, useToast } from "../primitives";
import type { Playback } from "./Timeline";

/** Runs one pin change at a time, reloads the match after it and says how it went. */
function usePinChange(match: StoredMatch) {
  const { m, locale } = useI18n();
  const toast = useToast();
  const queryClient = useQueryClient();
  const [busy, setBusy] = useState(false);
  const { game, id } = match.summary;

  async function run(change: () => Promise<unknown>, done: string) {
    setBusy(true);
    try {
      await change();
      toast(done);
      await queryClient.invalidateQueries({ queryKey: matchKey(game, id) });
    } catch (failure) {
      toast(failureText(failure, m, locale), "critical");
    } finally {
      setBusy(false);
    }
  }
  return { busy, run, game, id };
}

function wholeMatchPin(match: StoredMatch): Pin | undefined {
  return match.pins.find((p) => p.span === null);
}

export function PinMatchButton({ match }: { match: StoredMatch }) {
  const { m } = useI18n();
  const item = useItem(match.summary.game);
  const { busy, run, game, id } = usePinChange(match);
  const pin = wholeMatchPin(match);
  return (
    <Button
      variant={pin ? "primary" : "secondary"}
      size="sm"
      aria-pressed={pin !== undefined}
      disabled={busy}
      onClick={() =>
        void (pin
          ? run(() => removePin(game, id, pin.id), m.pins.matchUnpinned(item))
          : run(() => addPin(game, id, null), m.pins.matchPinned(item)))
      }
    >
      {pin ? m.pins.unpinMatch(item) : m.pins.pinMatch(item)}
    </Button>
  );
}

/** Under the timeline: pin what plays now, and the pinned moments with a way to unpin each. */
export function PinnedMoments({ match, playback }: { match: StoredMatch; playback?: Playback }) {
  const { m } = useI18n();
  const { busy, run, game, id } = usePinChange(match);
  const range = (span: Span) =>
    m.time.range(formatDuration(span.start_s), formatDuration(span.end_s));
  const moments = match.pins.flatMap((pin) => (pin.span === null ? [] : [{ pin, span: pin.span }]));

  return (
    <section className="pins" aria-label={m.pins.list}>
      {playback && (
        <Button
          variant="secondary"
          size="sm"
          disabled={busy}
          onClick={() => {
            const span = momentAt(
              match.summary.markers,
              playback.playheadS,
              match.summary.duration_s,
            );
            void run(() => addPin(game, id, span), m.pins.momentPinned(range(span)));
          }}
        >
          {m.pins.pinMoment}
        </Button>
      )}
      {moments.length > 0 && (
        <ul className="pin-list">
          {moments.map(({ pin, span }) => (
            <li key={pin.id} className="pin">
              {playback ? (
                <Pressable
                  className="pin-seek"
                  onClick={() => {
                    playback.onSeek(span.start_s);
                  }}
                >
                  <Num>{range(span)}</Num>
                </Pressable>
              ) : (
                <Num>{range(span)}</Num>
              )}
              <Button
                variant="ghost"
                size="sm"
                aria-label={m.pins.unpin(range(span))}
                disabled={busy}
                onClick={() =>
                  void run(() => removePin(game, id, pin.id), m.pins.unpinned(range(span)))
                }
              >
                ×
              </Button>
            </li>
          ))}
        </ul>
      )}
      <p className="pins-hint muted">{m.pins.hint}</p>
    </section>
  );
}
