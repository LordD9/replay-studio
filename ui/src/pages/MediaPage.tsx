import { useSearchParams } from "react-router";
import type { PendingStep } from "../api/generated/PendingStep";
import type { Processing } from "../api/generated/Processing";
import type { Reception } from "../api/generated/Reception";
import type { RunningStep } from "../api/generated/RunningStep";
import { useProcessing, useReceptions } from "../api/queries";
import { MatchRef, useMatchSummaries } from "../components/MatchRef";
import { QueryView } from "../components/QueryView";
import { formatAgo, formatBytesOf, formatPercent, formatRate, formatUnix } from "../format";
import { gameLabel } from "../games";
import { useI18n, useItem } from "../i18n";
import { Badge, Card, EmptyState, Loading, Message, Num, Skeleton, Tabs } from "../primitives";
import { StoragePanel } from "./StoragePanel";

const TABS = ["receptions", "processing", "storage"] as const;
type MediaTab = (typeof TABS)[number];

function isTab(value: string | null): value is MediaTab {
  return TABS.some((tab) => tab === value);
}

function ListLoading() {
  return (
    <Loading className="media-list">
      <Skeleton shape="row" />
      <Skeleton shape="row" />
    </Loading>
  );
}

function ReceptionItem({ reception }: { reception: Reception }) {
  const { m, locale } = useI18n();
  const item = useItem(reception.game);
  const summaryOf = useMatchSummaries();
  const { state } = reception;
  const stalled = state.state === "receiving" && state.stalled;
  const badge =
    state.state === "receiving"
      ? stalled
        ? { tone: "warn" as const, label: m.media.state.stalled }
        : { tone: "info" as const, label: m.media.state.receiving }
      : state.state === "complete"
        ? { tone: "good" as const, label: m.media.state.complete }
        : { tone: "critical" as const, label: m.media.state.failed };
  const title = reception.match_ids.map((id) => m.storage.match(id, item)).join(", ");
  return (
    <li className="media-item">
      <div className="media-item-head">
        <span className="media-item-title">
          {reception.match_ids.map((id) => (
            <MatchRef
              key={id}
              game={reception.game}
              id={id}
              summary={summaryOf(reception.game, id)}
            />
          ))}
        </span>
        <Badge kind="status" tone={badge.tone} label={badge.label} />
      </div>
      <p className="muted">
        {reception.device === null ? m.media.unknownDevice : m.media.from(reception.device)}
      </p>
      {state.state === "receiving" && (
        <progress
          className="media-progress"
          value={reception.received}
          max={reception.size}
          aria-label={m.media.progress(title)}
        />
      )}
      <dl className="media-meta">
        <div>
          <dt>{m.media.received}</dt>
          <dd>
            <Num>{formatBytesOf(reception.received, reception.size, locale)}</Num>
          </dd>
        </div>
        {reception.rate_bps !== null && (
          <div>
            <dt>{m.media.rate}</dt>
            <dd>
              <Num>{formatRate(reception.rate_bps, locale)}</Num>
            </dd>
          </div>
        )}
        {state.state === "receiving" && (
          <div>
            <dt>{m.media.lastChunk}</dt>
            <dd>
              <Num>
                {reception.last_chunk_at === null
                  ? m.media.noChunk
                  : formatAgo(state.idle_s, locale)}
              </Num>
            </dd>
          </div>
        )}
        {reception.finished_at !== null && (
          <div>
            <dt>{m.media.finished}</dt>
            <dd>
              <Num>{formatUnix(reception.finished_at, locale)}</Num>
            </dd>
          </div>
        )}
      </dl>
      {stalled && (
        <Message tone="warn" role="status">
          {m.media.stalled}
        </Message>
      )}
      {state.state === "failed" && (
        <Message tone="critical" role="alert">
          {state.reason}
        </Message>
      )}
    </li>
  );
}

function Receptions() {
  const { m } = useI18n();
  const receptions = useReceptions();
  return (
    <QueryView query={receptions} loading={<ListLoading />}>
      {(list) =>
        list.length === 0 ? (
          <EmptyState icon="film" headingLevel={3} title={m.media.noReceptions}>
            <p>{m.media.noReceptionsHint}</p>
          </EmptyState>
        ) : (
          <ul className="media-list">
            {list.map((reception) => (
              <ReceptionItem key={reception.sha256} reception={reception} />
            ))}
          </ul>
        )
      }
    </QueryView>
  );
}

function Running({ step }: { step: RunningStep }) {
  const { m, locale } = useI18n();
  const summaryOf = useMatchSummaries();
  const name = m.media.step[step.step];
  return (
    <Card className="media-running" aria-label={m.media.running}>
      <div className="media-item-head">
        <h3>{m.media.running}</h3>
        {step.progress !== null && <Num>{formatPercent(step.progress, locale)}</Num>}
      </div>
      <p className="media-item-title">
        <span>{name}</span>
        {step.match_id === null ? (
          <span className="muted">{gameLabel(step.game)}</span>
        ) : (
          <MatchRef
            game={step.game}
            id={step.match_id}
            summary={summaryOf(step.game, step.match_id)}
          />
        )}
      </p>
      {step.progress !== null && (
        <progress
          className="media-progress"
          value={step.progress}
          max={1}
          aria-label={m.media.stepOf(name, step.match_id ?? step.sha256)}
        />
      )}
      <p className="muted">
        {m.media.started} <Num>{formatUnix(step.started_at, locale)}</Num>
      </p>
    </Card>
  );
}

function PendingItem({ step }: { step: PendingStep }) {
  const { m } = useI18n();
  const summaryOf = useMatchSummaries();
  return (
    <li className="media-item">
      <div className="media-item-head">
        <span className="media-item-title">
          {step.step !== null && <span>{m.media.step[step.step]}</span>}
          <MatchRef
            game={step.game}
            id={step.match_id}
            summary={summaryOf(step.game, step.match_id)}
          />
        </span>
        {step.failure === null ? (
          <Badge kind="status" tone="info" label={m.media.queued} />
        ) : (
          <Badge kind="status" tone="critical" label={m.media.state.failed} />
        )}
      </div>
      {step.failure !== null && (
        <Message tone="critical" role="alert">
          {m.media.stepFailed(step.failure)}
        </Message>
      )}
    </li>
  );
}

function ProcessingView({ processing }: { processing: Processing }) {
  const { m } = useI18n();
  if (processing.running === null && processing.queue.length === 0) {
    return (
      <>
        {processing.waiting_for_game && (
          <Message tone="info" role="status">
            {m.media.waitingForGame}
          </Message>
        )}
        <EmptyState icon="check" headingLevel={3} title={m.media.noProcessing}>
          <p>{m.media.noProcessingHint}</p>
        </EmptyState>
      </>
    );
  }
  return (
    <>
      {processing.waiting_for_game && (
        <Message tone="info" role="status">
          {m.media.waitingForGame}
        </Message>
      )}
      {processing.running !== null && <Running step={processing.running} />}
      {processing.queue.length > 0 && (
        <section className="media-panel" aria-label={m.media.queue}>
          <h3>{m.media.queue}</h3>
          <ul className="media-list">
            {processing.queue.map((step) => (
              <PendingItem key={step.sha256} step={step} />
            ))}
          </ul>
        </section>
      )}
    </>
  );
}

function ProcessingPanel() {
  const processing = useProcessing();
  return (
    <QueryView query={processing} loading={<ListLoading />}>
      {(data) => <ProcessingView processing={data} />}
    </QueryView>
  );
}

/** What the server receives, what its media worker does, and the disk each game takes. */
export function MediaPage() {
  const { m } = useI18n();
  const [search] = useSearchParams();
  const asked = search.get("tab");
  return (
    <section className="page-form">
      <div className="page-head">
        <h1>{m.media.title}</h1>
      </div>
      <p className="muted">{m.media.hint}</p>
      <Tabs
        label={m.media.tabs}
        initial={isTab(asked) ? asked : "receptions"}
        tabs={[
          { id: "receptions", label: m.media.receptions, panel: <Receptions /> },
          {
            id: "processing",
            label: m.media.processing,
            panel: (
              <div className="media-panel">
                <ProcessingPanel />
              </div>
            ),
          },
          { id: "storage", label: m.media.storage, panel: <StoragePanel /> },
        ]}
      />
    </section>
  );
}
