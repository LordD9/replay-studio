import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { chooseAccent, chooseGames, chooseTheme } from "../api/client";
import type { Accent } from "../api/generated/Accent";
import type { Game } from "../api/generated/Game";
import type { Theme } from "../api/generated/Theme";
import { PREFERENCES, useAccent, usePreferences, useTheme } from "../api/queries";
import { GamesPicker } from "../components/GamesPicker";
import { QueryView } from "../components/QueryView";
import { ALL_GAMES, gameLabel } from "../games";
import { ALL_THEMES } from "../themes";
import { useI18n } from "../i18n";
import {
  AccentSwatches,
  Button,
  Card,
  Choice,
  Loading,
  Message,
  Skeleton,
  useToast,
} from "../primitives";
import { failureText } from "./failure";

function GamesLoading() {
  return (
    <Loading className="page-form">
      <Skeleton shape="title" width={50} />
      <Card>
        <Skeleton shape="block" />
      </Card>
    </Loading>
  );
}

/**
 * The games the server lists, and the colour each game wears. The Windows app adds its own games here
 * too, and this page can remove one. A colour applies as soon as it is picked.
 */
export function GamesPage() {
  const preferences = usePreferences();
  return (
    <QueryView query={preferences} loading={<GamesLoading />}>
      {(data) => <GamesForm saved={data.games} />}
    </QueryView>
  );
}

function GamesForm({ saved }: { saved: readonly Game[] }) {
  const { m, locale } = useI18n();
  const toast = useToast();
  const queryClient = useQueryClient();
  const [games, setGames] = useState<Game[]>([...saved]);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function pickTheme(theme: Theme) {
    setBusy(true);
    setError(null);
    try {
      queryClient.setQueryData(PREFERENCES, await chooseTheme(theme));
      toast(m.gamesPage.themeSaved);
    } catch (failure) {
      setError(failureText(failure, m, locale));
    } finally {
      setBusy(false);
    }
  }

  async function pickAccent(game: Game, accent: Accent) {
    setBusy(true);
    setError(null);
    try {
      queryClient.setQueryData(PREFERENCES, await chooseAccent(game, accent));
      toast(m.gamesPage.accentSaved);
    } catch (failure) {
      setError(failureText(failure, m, locale));
    } finally {
      setBusy(false);
    }
  }

  async function save() {
    if (games.length === 0) {
      setError(m.problem.games);
      return;
    }
    setBusy(true);
    setError(null);
    try {
      queryClient.setQueryData(PREFERENCES, await chooseGames(games));
      toast(m.gamesPage.saved);
    } catch (failure) {
      setError(failureText(failure, m, locale));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="page-form">
      <div className="page-head">
        <h1>{m.account.games}</h1>
      </div>
      <p className="muted">{m.gamesPage.hint}</p>
      <Card>
        <GamesPicker
          games={games}
          onChange={(next) => {
            setGames(next);
            setError(null);
          }}
        />
      </Card>
      <Card>
        <h2>{m.gamesPage.themeTitle}</h2>
        <p className="muted">{m.gamesPage.themeHint}</p>
        <div className="choices">
          <ThemeChoice disabled={busy} onPick={(theme) => void pickTheme(theme)} />
        </div>
      </Card>
      <Card>
        <h2>{m.gamesPage.accentTitle}</h2>
        <p className="muted">{m.gamesPage.accentHint}</p>
        <div className="fields">
          {ALL_GAMES.map((game) => (
            <GameAccent
              key={game}
              game={game}
              disabled={busy}
              onPick={(accent) => void pickAccent(game, accent)}
            />
          ))}
        </div>
      </Card>
      {error !== null && (
        <Message tone="critical" role="alert">
          {error}
        </Message>
      )}
      <div className="actions">
        <Button disabled={busy} onClick={() => void save()}>
          {busy ? m.gamesPage.saving : m.gamesPage.save}
        </Button>
      </div>
    </section>
  );
}

function GameAccent({
  game,
  disabled,
  onPick,
}: {
  game: Game;
  disabled: boolean;
  onPick: (accent: Accent) => void;
}) {
  const { m } = useI18n();
  const accent = useAccent(game);
  return (
    <AccentSwatches
      legend={gameLabel(game)}
      name={`accent-${game}`}
      value={accent}
      label={(accent) => m.gamesPage.accentOption(m.accents[accent], gameLabel(game))}
      disabled={disabled}
      onSelect={onPick}
    />
  );
}

/** The theme of the whole UI, chosen from `ALL_THEMES`: one radio per look. */
function ThemeChoice({ disabled, onPick }: { disabled: boolean; onPick: (theme: Theme) => void }) {
  const { m } = useI18n();
  const theme = useTheme();
  return (
    <fieldset className="swatches" disabled={disabled}>
      <legend>{m.gamesPage.themeLegend}</legend>
      <div className="choices">
        {ALL_THEMES.map((option) => (
          <Choice
            key={option}
            name="theme"
            title={m.themes[option].name}
            description={m.themes[option].description}
            checked={theme === option}
            onSelect={() => {
              onPick(option);
            }}
          />
        ))}
      </div>
    </fieldset>
  );
}
