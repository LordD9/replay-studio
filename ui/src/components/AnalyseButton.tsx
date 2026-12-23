import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";
import { startAnalysis } from "../api/client";
import type { AnalysisStatus } from "../api/generated/AnalysisStatus";
import type { Game } from "../api/generated/Game";
import { analysisKey, matchKey, useAgent, useAnalysis } from "../api/queries";
import { failureText } from "../auth/failure";
import { formatCount } from "../format";
import { isDesktop } from "../desktop/api";
import { useI18n, useItem } from "../i18n";
import { Button, Message, useToast } from "../primitives";

function Analysis({ game, id }: { game: Game; id: string }) {
  const { m, locale } = useI18n();
  const item = useItem(game);
  const toast = useToast();
  const queryClient = useQueryClient();
  const status = useAnalysis(game, id);
  const state = status.data?.state;
  const [starting, setStarting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const before = useRef(state);

  useEffect(() => {
    if (before.current === "running" && state === "done") {
      void queryClient.invalidateQueries({ queryKey: matchKey(game, id) });
      toast(m.analysis.done);
    }
    before.current = state;
  }, [state, queryClient, game, id, toast, m]);

  async function start() {
    setStarting(true);
    setError(null);
    try {
      const running: AnalysisStatus = await startAnalysis(game, id);
      queryClient.setQueryData(analysisKey(game, id), running);
    } catch (failure) {
      setError(
        failureText(failure, m, locale, { 403: m.analysis.forbidden, 409: m.analysis.noAgent }),
      );
    } finally {
      setStarting(false);
    }
  }

  const running = state === "running";
  return (
    <>
      <Button
        variant="secondary"
        size="sm"
        disabled={running || starting}
        aria-busy={running}
        onClick={() => void start()}
      >
        {running ? m.analysis.running : m.analysis.button}
      </Button>
      {status.data?.state === "done" && (
        <span className="muted">
          {m.analysis.cost(
            formatCount(status.data.usage.prompt_tokens, locale),
            formatCount(status.data.usage.completion_tokens, locale),
          )}
        </span>
      )}
      {status.data?.state === "failed" && !running && (
        <Message tone="critical" role="alert">
          {m.analysis.failed(status.data.reason, item)}
        </Message>
      )}
      {error !== null && (
        <Message tone="critical" role="alert">
          {error}
        </Message>
      )}
    </>
  );
}

/**
 * Asks the review model set up on the AI assistant page to review the match. Absent without one, and in the
 * Windows app, whose window calls the server with a device token that the server refuses for this.
 */
export function AnalyseButton({ game, id }: { game: Game; id: string }) {
  const agent = useAgent();
  if (isDesktop() || agent.data === null || agent.data === undefined) {
    return null;
  }
  return <Analysis game={game} id={id} />;
}
