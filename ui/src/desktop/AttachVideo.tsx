import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import type { AttachVideo as AttachRequest } from "../api/generated/AttachVideo";
import type { StoredMatch } from "../api/generated/StoredMatch";
import type { Suggestion } from "../api/generated/Suggestion";
import { useI18n, useItem } from "../i18n";
import { Button, Message, useToast } from "../primitives";
import { attachVideo, DESKTOP_STATE, dismissSuggestion, isDesktop, useDesktopState } from "./api";

/** `D:\Videos\Dawn of War IV\match.mp4` → `D:\Videos\Dawn of War IV`. */
function folderOf(file: string): string {
  const cut = Math.max(file.lastIndexOf("/"), file.lastIndexOf("\\"));
  return cut > 0 ? file.slice(0, cut) : file;
}

function useAttach(match: StoredMatch) {
  const { m } = useI18n();
  const toast = useToast();
  const queryClient = useQueryClient();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function attach(replace: boolean, file?: string) {
    setBusy(true);
    setError(null);
    try {
      const request: AttachRequest = {
        game: match.summary.game,
        match_id: match.summary.id,
        started_at: match.summary.started_at,
        replace,
      };
      const attached = await attachVideo(file === undefined ? request : { ...request, file });
      if (attached.file !== null) {
        toast(m.attach.queued);
        await queryClient.invalidateQueries({ queryKey: DESKTOP_STATE });
      }
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : String(failure));
    } finally {
      setBusy(false);
    }
  }

  async function dismiss() {
    setBusy(true);
    try {
      await dismissSuggestion({ match_id: match.summary.id });
      await queryClient.invalidateQueries({ queryKey: DESKTOP_STATE });
    } finally {
      setBusy(false);
    }
  }

  return { busy, error, attach, dismiss };
}

function Failure({ error }: { error: string | null }) {
  return error === null ? null : (
    <Message tone="critical" role="alert">
      {error}
    </Message>
  );
}

/**
 * For a match without a video, in the Windows app: the video the agent found for it, else a file picker.
 * Uploads once the game is closed, through the same queue as a recording.
 */
export function AttachVideo({ match }: { match: StoredMatch }) {
  const desktop = isDesktop();
  const state = useDesktopState(desktop);
  if (!desktop) {
    return null;
  }
  const suggestion = state.data?.suggestions.find((s) => s.match_id === match.summary.id);
  return <AttachActions match={match} suggestion={suggestion} />;
}

function AttachActions({
  match,
  suggestion,
}: {
  match: StoredMatch;
  suggestion: Suggestion | undefined;
}) {
  const { m } = useI18n();
  const item = useItem(match.summary.game);
  const { busy, error, attach, dismiss } = useAttach(match);
  if (suggestion === undefined) {
    return (
      <div className="attach-video">
        <Button variant="secondary" disabled={busy} onClick={() => void attach(false)}>
          {m.attach.action}
        </Button>
        <Failure error={error} />
      </div>
    );
  }
  return (
    <div className="attach-video" role="group" aria-label={m.attach.action}>
      <p>{m.attach.suggested(<code>{folderOf(suggestion.file)}</code>, item)}</p>
      <div className="actions">
        <Button
          variant="secondary"
          disabled={busy}
          onClick={() => void attach(false, suggestion.file)}
        >
          {m.attach.accept}
        </Button>
        <Button variant="ghost" disabled={busy} onClick={() => void dismiss()}>
          {m.attach.ignore}
        </Button>
      </div>
      <Failure error={error} />
    </div>
  );
}

/** For a match with a video, in the Windows app. The current video goes once the new one is uploaded. */
export function ReplaceVideo({ match }: { match: StoredMatch }) {
  const { m } = useI18n();
  const { busy, error, attach } = useAttach(match);
  const [confirming, setConfirming] = useState(false);
  if (!isDesktop() || match.media.length === 0) {
    return null;
  }
  if (!confirming) {
    return (
      <Button
        variant="secondary"
        size="sm"
        onClick={() => {
          setConfirming(true);
        }}
      >
        {m.attach.replace}
      </Button>
    );
  }
  return (
    <div className="attach-video" role="group" aria-label={m.attach.replace}>
      <p>{m.attach.replaceConfirm}</p>
      <div className="actions">
        <Button
          variant="secondary"
          size="sm"
          disabled={busy}
          onClick={() =>
            void attach(true).then(() => {
              setConfirming(false);
            })
          }
        >
          {m.attach.replacePick}
        </Button>
        <Button
          variant="ghost"
          size="sm"
          disabled={busy}
          onClick={() => {
            setConfirming(false);
          }}
        >
          {m.attach.cancel}
        </Button>
      </div>
      <Failure error={error} />
    </div>
  );
}
