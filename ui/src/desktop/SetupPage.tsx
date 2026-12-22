import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { useNavigate } from "react-router";
import type { DesktopState } from "../api/generated/DesktopState";
import { PREFERENCES } from "../api/queries";
import { useI18n } from "../i18n";
import type { Messages } from "../i18n/en";
import { Button, Icon, Message, Num } from "../primitives";
import { DESKTOP_STATE, saveSettings, shareGames } from "./api";
import { type Draft, draftFrom, draftProblem, type Problem, stepProblem, toSave } from "./draft";
import { GamesStep, LogStep, ModeStep, RecordingStep, StartupStep } from "./steps";
import { paths } from "../paths";

const STEPS = [
  "games",
  "server",
  "recording",
  "log",
  "startup",
] as const satisfies readonly (keyof Messages["desktop"]["steps"])[];

type Failure = { problem: Problem } | { message: string };

/** First run: one question per step, then the settings are saved and the agent starts. */
export function SetupPage({ state }: { state: DesktopState }) {
  const { m } = useI18n();
  const [draft, setDraft] = useState<Draft>(() => draftFrom(state));
  const [step, setStep] = useState(0);
  const [failure, setFailure] = useState<Failure | null>(null);
  const [saving, setSaving] = useState(false);
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  const change = (patch: Partial<Draft>) => {
    setDraft((current) => ({ ...current, ...patch }));
    setFailure(null);
  };
  const last = step === STEPS.length - 1;
  const current = STEPS[step] ?? "games";

  async function finish() {
    const problem = draftProblem(draft);
    if (problem !== null) {
      setFailure({ problem });
      return;
    }
    setSaving(true);
    try {
      const saved = await saveSettings(toSave(draft));
      queryClient.setQueryData(PREFERENCES, await shareGames(draft.games));
      queryClient.setQueryData(DESKTOP_STATE, saved);
      await navigate(paths.matches);
    } catch (error) {
      setFailure({ message: error instanceof Error ? error.message : String(error) });
    } finally {
      setSaving(false);
    }
  }

  function next() {
    const problem = stepProblem(step, draft);
    if (problem !== null) {
      setFailure({ problem });
      return;
    }
    setStep(step + 1);
  }

  return (
    <section className="page-form setup">
      <div className="setup-head">
        <h1>{m.desktop.welcome}</h1>
        <p className="muted">{m.desktop.welcomeHint}</p>
      </div>
      <ol className="stepper" aria-label={m.desktop.progress}>
        {STEPS.map((name, index) => (
          <li
            key={name}
            className="stepper-step"
            data-state={index < step ? "done" : index === step ? "current" : "todo"}
            aria-current={index === step ? "step" : undefined}
          >
            <span className="stepper-dot" aria-hidden="true">
              {index < step ? <Icon name="check" /> : <Num>{index + 1}</Num>}
            </span>
            <span className="stepper-label">{m.desktop.steps[name]}</span>
          </li>
        ))}
      </ol>
      <p className="sr-only">
        {m.desktop.stepOf(step + 1, STEPS.length, m.desktop.steps[current])}
      </p>
      {state.settings_error !== null && (
        <Message tone="critical" role="alert">
          {m.desktop.settingsUnreadable(state.settings_error)}
        </Message>
      )}
      {current === "games" && <GamesStep draft={draft} change={change} />}
      {current === "server" && <ModeStep draft={draft} change={change} token={state.token} />}
      {current === "recording" && <RecordingStep draft={draft} change={change} />}
      {current === "log" && <LogStep draft={draft} change={change} detected={state.detected} />}
      {current === "startup" && <StartupStep draft={draft} change={change} />}
      {failure !== null && (
        <Message tone="critical" role="alert">
          {"problem" in failure ? m.problem[failure.problem] : failure.message}
        </Message>
      )}
      <div className="actions">
        {step > 0 && (
          <Button
            variant="ghost"
            onClick={() => {
              setStep(step - 1);
              setFailure(null);
            }}
          >
            {m.desktop.back}
          </Button>
        )}
        {last ? (
          <Button disabled={saving} onClick={() => void finish()}>
            {saving ? m.desktop.starting : m.desktop.finish}
          </Button>
        ) : (
          <Button onClick={next}>{m.desktop.next}</Button>
        )}
      </div>
    </section>
  );
}
