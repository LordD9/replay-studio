import { matchPath, useLocation, useSearchParams } from "react-router";
import type { Game } from "./api/generated/Game";
import { useEnabledGames } from "./api/queries";
import { pickGame } from "./games";
import { GAME_PARAM, paths } from "./paths";

export interface CurrentGame {
  /** The game the app shows: a match page's own game, else the one in the address. */
  game: Game;
  /** The games the server shows. */
  games: readonly Game[];
  /** True when the player can pick, so the header shows the switcher and links carry the game. */
  switchable: boolean;
  /** The game to write into a link to another place, or `null` to leave the address as it is. */
  linkGame: Game | null;
  /** The game to ask the server for, or `null` for every game, as before games were a choice. */
  listedGame: Game | null;
  onMatchPage: boolean;
}

export function useCurrentGame(): CurrentGame {
  const games = useEnabledGames();
  const { pathname } = useLocation();
  const [params] = useSearchParams();
  const ofMatch = matchPath(paths.matchRoute, pathname)?.params.game ?? null;
  const requested = params.get(GAME_PARAM);
  const game = ofMatch === null ? pickGame(games, requested) : pickGame(games, ofMatch, true);
  const switchable = games.length > 1;
  return {
    game,
    games,
    switchable,
    linkGame: switchable ? game : null,
    listedGame: switchable || (requested !== null && ofMatch === null) ? game : null,
    onMatchPage: ofMatch !== null,
  };
}
