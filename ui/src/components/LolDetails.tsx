import { formatDuration, formatPercent } from "../format";
import { useI18n } from "../i18n";
import type { LolDetail } from "../lol";
import { Card, Num, Stat } from "../primitives";

/** Match-page breakdown of a League of Legends game's KPIs, objectives, deaths by phase, and item timings. */
export function LolDetails({ detail }: { detail: LolDetail | null }) {
  const { m, locale } = useI18n();
  if (detail === null) {
    return null;
  }
  const { kpis } = detail;
  const kdaText = `${String(kpis.kills)}/${String(kpis.deaths)}/${String(kpis.assists)}`;
  const kdaRatio = kpis.kda_ratio.toFixed(2);
  const csPerMin = kpis.cs_per_min.toFixed(1);
  const wardScore = Number.isInteger(kpis.ward_score)
    ? String(kpis.ward_score)
    : kpis.ward_score.toFixed(1);
  const csBenchmarks = [
    kpis.cs_at_10 === null ? null : { label: m.lol.csAt10, value: kpis.cs_at_10 },
    kpis.cs_at_15 === null ? null : { label: m.lol.csAt15, value: kpis.cs_at_15 },
    kpis.cs_at_20 === null ? null : { label: m.lol.csAt20, value: kpis.cs_at_20 },
  ].filter((entry): entry is { label: string; value: number } => entry !== null);

  return (
    <Card as="section" className="lol-details" aria-label={m.lol.title}>
      <h2 className="lol-details-title">{m.lol.title}</h2>
      <div className="lol-stats-grid">
        <Stat
          label={m.lol.kda}
          value={kdaText}
          sub={
            kpis.kill_participation === null
              ? m.lol.kdaRatio(kdaRatio)
              : `${m.lol.kdaRatio(kdaRatio)} · ${m.lol.kp(formatPercent(kpis.kill_participation, locale))}`
          }
        />
        <Stat
          label={m.lol.cs}
          value={String(kpis.creep_score)}
          sub={m.lol.csPerMin(csPerMin)}
        />
        <Stat label={m.lol.wardScore} value={wardScore} />
        <Stat
          label={m.lol.phaseDeaths}
          value={`${String(kpis.phase_deaths.early)}/${String(kpis.phase_deaths.mid)}/${String(kpis.phase_deaths.late)}`}
          sub={m.lol.phaseDeathsHint}
        />
      </div>

      {csBenchmarks.length > 0 && (
        <div className="lol-row">
          <h3 className="lol-section-label">{m.lol.csBenchmarks}</h3>
          <dl className="lol-kv-list">
            {csBenchmarks.map((entry) => (
              <div key={entry.label}>
                <dt>{entry.label}</dt>
                <dd>
                  <Num>{entry.value}</Num>
                </dd>
              </div>
            ))}
          </dl>
        </div>
      )}

      <div className="lol-row">
        <h3 className="lol-section-label">{m.lol.objectives}</h3>
        <dl className="lol-kv-list">
          <div>
            <dt>{m.lol.dragons}</dt>
            <dd>
              <Num>{kpis.dragons_killed}</Num>
            </dd>
          </div>
          <div>
            <dt>{m.lol.heralds}</dt>
            <dd>
              <Num>{kpis.heralds_killed}</Num>
            </dd>
          </div>
          <div>
            <dt>{m.lol.grubs}</dt>
            <dd>
              <Num>{kpis.horde_killed}</Num>
            </dd>
          </div>
          <div>
            <dt>{m.lol.barons}</dt>
            <dd>
              <Num>{kpis.barons_killed}</Num>
            </dd>
          </div>
          <div>
            <dt>{m.lol.turrets}</dt>
            <dd>
              <Num>{kpis.turrets_killed}</Num>
            </dd>
          </div>
        </dl>
      </div>

      <div className="lol-row">
        <h3 className="lol-section-label">{m.lol.itemTimings}</h3>
        {kpis.item_timings.length === 0 ? (
          <p className="muted">{m.lol.noItems}</p>
        ) : (
          <ol className="lol-items">
            {kpis.item_timings.map((item) => (
              <li key={`${item.item_id}-${item.t_s}`}>
                <Num>{formatDuration(item.t_s)}</Num> <span>{item.display_name}</span>
              </li>
            ))}
          </ol>
        )}
      </div>
    </Card>
  );
}
