import type { Game } from "../api/generated/Game";
import { ALL_GAMES, gameLabel } from "../games";
import { useI18n } from "../i18n";
import { Choice } from "../primitives";

/**
 * Every game the Studio knows, each a checkbox. The setup, the desktop settings and the web settings
 * all choose games with it. `games` stays in the order of `ALL_GAMES`.
 */
export function GamesPicker({
  games,
  onChange,
}: {
  games: readonly Game[];
  onChange: (games: Game[]) => void;
}) {
  const { m } = useI18n();
  return (
    <div className="fields">
      {ALL_GAMES.map((game) => (
        <Choice
          key={game}
          type="checkbox"
          name="games"
          title={gameLabel(game)}
          description={m.games.about[game]}
          checked={games.includes(game)}
          onSelect={() => {
            onChange(ALL_GAMES.filter((g) => (g === game) !== games.includes(g)));
          }}
        />
      ))}
    </div>
  );
}
