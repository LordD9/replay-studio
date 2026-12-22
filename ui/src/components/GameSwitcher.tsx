import { useNavigate, useSearchParams } from "react-router";
import type { Game } from "../api/generated/Game";
import { useCurrentGame } from "../currentGame";
import { gameLabel } from "../games";
import { useI18n } from "../i18n";
import { GAME_PARAM, paths } from "../paths";
import { Select } from "../primitives";

/** Picks the game the whole app shows. Absent while the server shows one game. */
export function GameSwitcher() {
  const { m } = useI18n();
  const { game, games, switchable, onMatchPage } = useCurrentGame();
  const navigate = useNavigate();
  const [params, setParams] = useSearchParams();
  if (!switchable) {
    return null;
  }
  const pick = (next: Game) => {
    if (onMatchPage) {
      // A match belongs to its game, so the other game's matches are what the player came for.
      void navigate(paths.inGame(paths.matches, next));
      return;
    }
    const search = new URLSearchParams(params);
    search.set(GAME_PARAM, next);
    setParams(search);
  };
  return (
    <div className="game-switcher">
      <Select<Game>
        label={m.app.game}
        hideLabel
        size="sm"
        value={game}
        options={games.map((g) => ({ value: g, label: gameLabel(g) }))}
        onChange={pick}
      />
    </div>
  );
}
