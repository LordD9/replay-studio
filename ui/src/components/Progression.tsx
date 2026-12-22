import type { Progression as ProgressionData } from "../api/generated/Progression";
import { formatDuration, humanize } from "../format";
import { useI18n } from "../i18n";
import type { Messages } from "../i18n/en";
import { Num } from "../primitives";

function buildingName(building: string, m: Messages): string {
  switch (building) {
    case "chapel_barracks":
      return m.progression.chapelBarracks;
    case "armoury":
      return m.progression.armoury;
    case "sanctum":
      return m.progression.sanctum;
  }
  const production = /^production(\d+)$/.exec(building);
  if (production?.[1] !== undefined) {
    return m.progression.production(production[1]);
  }
  return building === "researchcenter" ? m.progression.researchcenter : humanize(building);
}

/** Tiers for a faction that has them, otherwise the first building of each kind in build order. */
export function Progression({ progression }: { progression: ProgressionData | null }) {
  const { m } = useI18n();
  if (progression === null) {
    return null;
  }
  const steps =
    progression.kind === "tiers"
      ? progression.reached.map((r) => ({
          key: `tier-${String(r.tier)}`,
          label: m.progression.tier(String(r.tier)),
          t_s: r.t_s,
        }))
      : progression.built.map((b) => ({
          key: b.building,
          label: buildingName(b.building, m),
          t_s: b.t_s,
        }));
  const title = progression.kind === "tiers" ? m.progression.tiers : m.progression.milestones;
  const none = progression.kind === "tiers" ? m.progression.noTier : m.progression.noMilestone;
  return (
    <section className="progression" aria-label={title}>
      <h2 className="progression-title">{title}</h2>
      {steps.length === 0 ? (
        <p className="muted">{none}</p>
      ) : (
        <ol className="progression-steps">
          {steps.map((step) => (
            <li key={step.key}>
              <Num>{formatDuration(step.t_s)}</Num> {step.label}
            </li>
          ))}
        </ol>
      )}
    </section>
  );
}
