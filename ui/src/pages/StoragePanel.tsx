import { useQueryClient } from "@tanstack/react-query";
import { type SubmitEvent, useState } from "react";
import { Link } from "react-router";
import { saveStorage } from "../api/client";
import type { Importance } from "../api/generated/Importance";
import type { RetentionPolicy } from "../api/generated/RetentionPolicy";
import type { StorageReport } from "../api/generated/StorageReport";
import { STORAGE, useStorage } from "../api/queries";
import { failureText } from "../auth/failure";
import { QueryView } from "../components/QueryView";
import { formatBytes } from "../format";
import { gameLabel } from "../games";
import { useI18n } from "../i18n";
import {
  Button,
  Card,
  Input,
  Loading,
  Message,
  Num,
  Select,
  Skeleton,
  Stat,
  useToast,
} from "../primitives";
import { paths } from "../paths";

/** From the least kept to the most. */
const IMPORTANCES: readonly Importance[] = ["high", "medium", "low"];
const BYTES_PER_GB = 1e9;

type Late = Importance | "pins";

interface Draft {
  fullDays: string;
  spansDays: string;
  spansImportance: Importance;
  late: Late;
  quotaGb: string;
}

function draftOf(policy: RetentionPolicy): Draft {
  return {
    fullDays: String(policy.full_days),
    spansDays: String(policy.spans_days),
    spansImportance: policy.spans_importance,
    late: policy.late_importance ?? "pins",
    quotaGb: policy.quota_bytes === null ? "" : String(policy.quota_bytes / BYTES_PER_GB),
  };
}

/** Keeping later what was dropped sooner is refused by the server, so the picker never offers it. */
function lateChoices(spans: Importance): Late[] {
  return ["pins", ...IMPORTANCES.slice(0, IMPORTANCES.indexOf(spans) + 1)];
}

type Parsed = { policy: RetentionPolicy } | { error: "days" | "order" | "quota" };

function parse(draft: Draft): Parsed {
  const days = (text: string) => (/^\d+$/.test(text.trim()) ? Number(text.trim()) : null);
  const fullDays = days(draft.fullDays);
  const spansDays = days(draft.spansDays);
  if (fullDays === null || spansDays === null) {
    return { error: "days" };
  }
  if (spansDays < fullDays) {
    return { error: "order" };
  }
  const quota = draft.quotaGb.trim().replace(",", ".");
  const gb = quota === "" ? null : Number(quota);
  if (gb !== null && !(Number.isFinite(gb) && gb > 0)) {
    return { error: "quota" };
  }
  return {
    policy: {
      full_days: fullDays,
      spans_days: spansDays,
      spans_importance: draft.spansImportance,
      late_importance: draft.late === "pins" ? null : draft.late,
      quota_bytes: gb === null ? null : Math.round(gb * BYTES_PER_GB),
    },
  };
}

function NextPass({ report }: { report: StorageReport }) {
  const { m, locale } = useI18n();
  return (
    <section className="storage-next" aria-label={m.storage.next}>
      <h3>{m.storage.next}</h3>
      {report.next_pass.length === 0 ? (
        <p className="muted">{m.storage.nothing}</p>
      ) : (
        <ol className="storage-steps">
          {report.next_pass.map((step) => (
            <li key={`${step.sha256}-${step.reason.rule}`} className="storage-step">
              <Link to={paths.match(report.game, step.match_id)}>
                {m.storage.match(step.match_id)}
              </Link>
              <span>{m.storage.action[step.action]}</span>
              <span className="muted">
                {m.storage.reason(
                  step.reason.rule,
                  step.reason.rule === "age" ? step.reason.days : 0,
                )}
              </span>
              <Num>{formatBytes(step.frees_bytes, locale)}</Num>
            </li>
          ))}
        </ol>
      )}
      {report.over_quota && (
        <Message tone="warn" role="status">
          {m.storage.overQuota}
        </Message>
      )}
    </section>
  );
}

function GameStorage({ report }: { report: StorageReport }) {
  const { m, locale } = useI18n();
  const toast = useToast();
  const queryClient = useQueryClient();
  const [draft, setDraft] = useState(() => draftOf(report.policy));
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const game = gameLabel(report.game);
  const edit = (change: Partial<Draft>) => {
    setDraft((d) => ({ ...d, ...change }));
    setError(null);
  };
  const keepOptions = <V extends Late>(choices: readonly V[]) =>
    choices.map((value) => ({ value, label: m.storage.keep[value] }));

  async function submit(event: SubmitEvent<HTMLElement>) {
    event.preventDefault();
    const parsed = parse(draft);
    if ("error" in parsed) {
      setError(m.storage.invalid[parsed.error]);
      return;
    }
    setBusy(true);
    try {
      const saved = await saveStorage(report.game, parsed.policy);
      setDraft(draftOf(saved.policy));
      toast(m.storage.saved(game));
      await queryClient.invalidateQueries({ queryKey: STORAGE });
    } catch (failure) {
      setError(failureText(failure, m, locale));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Card as="form" className="storage" aria-label={game} onSubmit={(e) => void submit(e)}>
      <h2>{game}</h2>
      <dl className="stats-grid">
        <Stat
          label={m.storage.usage}
          value={<Num>{formatBytes(report.usage_bytes, locale)}</Num>}
        />
        <Stat
          label={m.storage.quota}
          value={
            report.policy.quota_bytes === null ? (
              m.storage.noQuota
            ) : (
              <Num>{formatBytes(report.policy.quota_bytes, locale)}</Num>
            )
          }
        />
        <Stat
          label={m.storage.frees}
          value={<Num>{formatBytes(report.frees_bytes, locale)}</Num>}
        />
      </dl>
      <h3>{m.storage.retention}</h3>
      <div className="storage-fields">
        <Input
          label={m.storage.fullDays}
          hint={m.storage.fullDaysHint}
          inputMode="numeric"
          value={draft.fullDays}
          onChange={(event) => {
            edit({ fullDays: event.target.value });
          }}
        />
        <Input
          label={m.storage.spansDays}
          hint={m.storage.spansDaysHint}
          inputMode="numeric"
          value={draft.spansDays}
          onChange={(event) => {
            edit({ spansDays: event.target.value });
          }}
        />
        <Select
          label={m.storage.spansImportance}
          value={draft.spansImportance}
          options={keepOptions(IMPORTANCES)}
          onChange={(spansImportance) => {
            const allowed = lateChoices(spansImportance);
            edit({ spansImportance, late: allowed.includes(draft.late) ? draft.late : "pins" });
          }}
        />
        <Select
          label={m.storage.lateImportance}
          value={draft.late}
          options={keepOptions(lateChoices(draft.spansImportance))}
          onChange={(late) => {
            edit({ late });
          }}
        />
        <Input
          label={m.storage.quotaLabel}
          hint={m.storage.quotaHint}
          inputMode="decimal"
          value={draft.quotaGb}
          onChange={(event) => {
            edit({ quotaGb: event.target.value });
          }}
        />
      </div>
      {error !== null && (
        <Message tone="critical" role="alert">
          {error}
        </Message>
      )}
      <div className="actions">
        <Button type="submit" disabled={busy}>
          {busy ? m.storage.saving : m.storage.save}
        </Button>
      </div>
      <NextPass report={report} />
    </Card>
  );
}

function StorageLoading() {
  return (
    <Loading className="page-form">
      <Card>
        <Skeleton shape="title" width={40} />
        <Skeleton shape="row" />
        <Skeleton shape="block" />
      </Card>
    </Loading>
  );
}

/** The storage tab of the media page: usage, quota and retention per game. */
export function StoragePanel() {
  const { m } = useI18n();
  const storage = useStorage();
  return (
    <div className="media-panel">
      <p className="muted">{m.storage.hint}</p>
      <QueryView query={storage} loading={<StorageLoading />}>
        {(reports) => (
          <>
            {reports.map((report) => (
              <GameStorage key={report.game} report={report} />
            ))}
          </>
        )}
      </QueryView>
    </div>
  );
}
