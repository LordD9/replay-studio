import type { Outcome } from "../api/generated/Outcome";

const LABELS: Record<Outcome, string> = { win: "Win", loss: "Loss", incomplete: "Incomplete" };

export function OutcomeBadge({ outcome }: { outcome: Outcome }) {
  return <span className={`badge outcome-${outcome}`}>{LABELS[outcome]}</span>;
}
