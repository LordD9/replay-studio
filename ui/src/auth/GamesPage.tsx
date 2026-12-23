import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { chooseGames } from "../api/client";
import type { Game } from "../api/generated/Game";
import { PREFERENCES, usePreferences } from "../api/queries";
import { GamesPicker } from "../components/GamesPicker";
import { QueryView } from "../components/QueryView";
import { useI18n } from "../i18n";
import { Button, Card, Loading, Message, Skeleton, useToast } from "../primitives";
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

/** The games the server lists. The Windows app adds its own here too, and this page can remove one. */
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
