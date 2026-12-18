import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";
import type { MatchSummary } from "../api/generated/MatchSummary";
import type { Tone } from "../api/generated/Tone";
import type { UploadJob } from "../api/generated/UploadJob";
import type { Uploads } from "../api/generated/Uploads";
import { MatchRef, useMatchSummaries } from "../components/MatchRef";
import { QueryView } from "../components/QueryView";
import { formatBytes, formatBytesOf, formatEta, formatRate } from "../format";
import { useI18n } from "../i18n";
import {
  Badge,
  Button,
  EmptyState,
  Loading,
  Message,
  Num,
  Skeleton,
  useToast,
} from "../primitives";
import { UPLOADS, pauseUploads, removeUpload, retryUpload, useUploads } from "./api";
import { fileName, uploadsLine } from "./uploads";

const TONE: Record<UploadJob["state"]["state"], Tone> = {
  waiting_for_game: "info",
  queued: "info",
  uploading: "info",
  paused: "warn",
  failed: "critical",
  done: "good",
};

function UploadItem({
  job,
  summary,
  onChange,
}: {
  job: UploadJob;
  summary: MatchSummary | undefined;
  onChange: (uploads: Uploads) => void;
}) {
  const { m, locale } = useI18n();
  const toast = useToast();
  const [confirming, setConfirming] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const cancel = useRef<HTMLButtonElement>(null);
  const removeButton = useRef<HTMLButtonElement>(null);
  const asked = useRef(false);
  const file = fileName(job.file);
  const { state } = job;

  useEffect(() => {
    if (confirming) {
      cancel.current?.focus();
    } else if (asked.current) {
      removeButton.current?.focus();
    }
  }, [confirming]);

  async function act(action: () => Promise<Uploads>, done: string) {
    setBusy(true);
    setError(null);
    try {
      onChange(await action());
      toast(done);
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : String(failure));
    } finally {
      setBusy(false);
      setConfirming(false);
    }
  }

  return (
    <li className="media-item">
      <div className="media-item-head">
        <MatchRef game={job.game} id={job.match_id} summary={summary} />
        <Badge kind="status" tone={TONE[state.state]} label={m.uploads.state[state.state]} />
      </div>
      {state.state === "uploading" && (
        <progress
          className="media-progress"
          value={job.sent ?? 0}
          max={job.size}
          aria-label={m.uploads.progress(file)}
        />
      )}
      <dl className="media-meta">
        <div>
          <dt>{m.uploads.file}</dt>
          <dd>{file}</dd>
        </div>
        <div>
          <dt>{m.uploads.sent}</dt>
          <dd>
            <Num>
              {job.sent === null
                ? formatBytes(job.size, locale)
                : formatBytesOf(job.sent, job.size, locale)}
            </Num>
          </dd>
        </div>
        {state.state === "uploading" && state.rate_bps !== null && (
          <div>
            <dt>{m.uploads.rate}</dt>
            <dd>
              <Num>{formatRate(state.rate_bps, locale)}</Num>
            </dd>
          </div>
        )}
        {state.state === "uploading" && state.eta_s !== null && (
          <div>
            <dt>{m.uploads.eta}</dt>
            <dd>
              <Num>{formatEta(state.eta_s)}</Num>
            </dd>
          </div>
        )}
      </dl>
      {state.state === "failed" && (
        <Message tone="critical" role="alert">
          {m.uploads.failed(state.reason)}
        </Message>
      )}
      {error !== null && (
        <Message tone="critical" role="alert">
          {error}
        </Message>
      )}
      {state.state !== "done" &&
        (confirming ? (
          <div className="device-confirm" role="group" aria-label={m.uploads.removeNamed(file)}>
            <p>{m.uploads.removeConfirm(file)}</p>
            <div className="actions">
              <Button
                ref={cancel}
                variant="ghost"
                disabled={busy}
                onClick={() => {
                  setConfirming(false);
                }}
              >
                {m.uploads.cancel}
              </Button>
              <Button
                variant="danger"
                disabled={busy}
                onClick={() => void act(() => removeUpload(job.id), m.uploads.removed(file))}
              >
                {m.uploads.removeYes}
              </Button>
            </div>
          </div>
        ) : (
          <div className="actions">
            {state.state === "failed" && (
              <Button
                variant="secondary"
                size="sm"
                disabled={busy}
                onClick={() => void act(() => retryUpload(job.id), m.uploads.retried)}
              >
                {m.uploads.retry}
              </Button>
            )}
            <Button
              ref={removeButton}
              variant="ghost"
              size="sm"
              aria-label={m.uploads.removeNamed(file)}
              onClick={() => {
                asked.current = true;
                setConfirming(true);
              }}
            >
              {m.uploads.remove}
            </Button>
          </div>
        ))}
    </li>
  );
}

function UploadsView({ uploads }: { uploads: Uploads }) {
  const { m, locale } = useI18n();
  const toast = useToast();
  const queryClient = useQueryClient();
  const summaryOf = useMatchSummaries();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const line = uploadsLine(uploads, m, locale);
  const onChange = (next: Uploads) => {
    queryClient.setQueryData(UPLOADS, next);
  };

  async function toggle() {
    setBusy(true);
    setError(null);
    try {
      onChange(await pauseUploads({ paused: !uploads.paused }));
      toast(uploads.paused ? m.uploads.resumedToast : m.uploads.pausedToast);
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : String(failure));
    } finally {
      setBusy(false);
    }
  }

  return (
    <>
      <div className="uploads-bar">
        <p className="uploads-line" role="status">
          {line !== null && <Num>{line}</Num>}
        </p>
        <Button disabled={busy} onClick={() => void toggle()}>
          {uploads.paused ? m.uploads.resume : m.uploads.pause}
        </Button>
      </div>
      {uploads.paused && (
        <Message tone="warn" role="status">
          {m.uploads.paused}
        </Message>
      )}
      {error !== null && (
        <Message tone="critical" role="alert">
          {error}
        </Message>
      )}
      {uploads.jobs.length === 0 ? (
        <EmptyState icon="film" title={m.uploads.emptyTitle}>
          <p>{m.uploads.empty}</p>
        </EmptyState>
      ) : (
        <ul className="media-list">
          {uploads.jobs.map((job) => (
            <UploadItem
              key={`${job.id}-${job.state.state}`}
              job={job}
              summary={summaryOf(job.game, job.match_id)}
              onChange={onChange}
            />
          ))}
        </ul>
      )}
    </>
  );
}

/** The Windows app's queue of recordings, with what each upload does now. */
export function UploadsPage() {
  const { m } = useI18n();
  const uploads = useUploads();
  return (
    <section className="page-form">
      <div className="page-head">
        <h1>{m.uploads.title}</h1>
      </div>
      <p className="muted">{m.uploads.hint}</p>
      <QueryView
        query={uploads}
        loading={
          <Loading className="media-list">
            <Skeleton shape="row" />
            <Skeleton shape="row" />
          </Loading>
        }
      >
        {(data) => <UploadsView uploads={data} />}
      </QueryView>
    </section>
  );
}
