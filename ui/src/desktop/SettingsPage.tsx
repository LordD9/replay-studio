import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { Link } from "react-router";
import type { DesktopState } from "../api/generated/DesktopState";
import { AUTH_STATE, PREFERENCES } from "../api/queries";
import { LanguageSelect } from "../components/LanguageSelect";
import { useI18n } from "../i18n";
import { Button, Card, Message, useToast } from "../primitives";
import { DESKTOP_STATE, saveSettings, shareGames } from "./api";
import { type Draft, draftFrom, draftProblem, toSave } from "./draft";
import { GamesStep, LogStep, ModeStep, RecordingStep, StartupStep } from "./steps";
import { paths } from "../paths";

/** Every wizard question on one page. Saving restarts what changed. */
export function SettingsPage({ state }: { state: DesktopState }) {
  const { m } = useI18n();
  const toast = useToast();
  const [draft, setDraft] = useState<Draft>(() => draftFrom(state));
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const queryClient = useQueryClient();
  const change = (patch: Partial<Draft>) => {
    setDraft((current) => ({ ...current, ...patch }));
    setError(null);
  };

  async function save() {
    const problem = draftProblem(draft);
    if (problem !== null) {
      setError(m.problem[problem]);
      return;
    }
    setSaving(true);
    try {
      const saved = await saveSettings(toSave(draft));
      queryClient.setQueryData(PREFERENCES, await shareGames(draft.games));
      queryClient.setQueryData(DESKTOP_STATE, saved);
      await queryClient.invalidateQueries({ queryKey: ["matches"] });
      await queryClient.invalidateQueries({ queryKey: AUTH_STATE });
      setDraft((current) => ({
        ...current,
        token: "",
        hasToken: current.hasToken || current.token.trim() !== "",
      }));
      toast(m.desktop.saved);
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : String(failure));
    } finally {
      setSaving(false);
    }
  }

  return (
    <section className="page-form settings">
      <div className="page-head">
        <h1>{m.desktop.settingsTitle}</h1>
        <span className="muted num">{m.desktop.version(state.version)}</span>
      </div>
      {state.error !== null && (
        <Message tone="critical" role="alert">
          {state.error}
        </Message>
      )}
      {state.failures.map((failure) => (
        <Message key={failure.part} tone="warn" role="alert">
          {m.desktop.retrying(m.desktop.failed[failure.part], <code>{failure.error}</code>)}
          {failure.part === "queue" && (
            <>
              {" "}
              <Link to={paths.uploads}>{m.uploads.see}</Link>
            </>
          )}
        </Message>
      ))}
      <Card className="step">
        <h2>{m.desktop.display}</h2>
        <LanguageSelect />
      </Card>
      <GamesStep draft={draft} change={change} />
      <ModeStep draft={draft} change={change} token={state.token} />
      <RecordingStep draft={draft} change={change} missed={state.pickup_miss} />
      <LogStep draft={draft} change={change} detected={state.detected} />
      <StartupStep draft={draft} change={change} />
      {error !== null && (
        <Message tone="critical" role="alert">
          {error}
        </Message>
      )}
      <div className="actions actions-sticky">
        <Button disabled={saving} onClick={() => void save()}>
          {saving ? m.desktop.saving : m.desktop.save}
        </Button>
      </div>
    </section>
  );
}
