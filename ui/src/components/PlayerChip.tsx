import type { PlayerSummary } from "../api/generated/PlayerSummary";
import { humanize } from "../format";

export function PlayerChip({ player }: { player: PlayerSummary }) {
  return (
    <span className={player.is_local ? "chip chip-local" : "chip"} title={player.id}>
      {humanize(player.role)}
      {player.is_local && <small>you</small>}
      {player.is_ai && <small>AI</small>}
    </span>
  );
}
