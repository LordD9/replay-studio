import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { useNavigate } from "react-router";
import type { DesktopState } from "../api/generated/DesktopState";
import { DESKTOP_STATE, saveSettings } from "./api";
import { type Draft, draftFrom, draftProblem, toSave } from "./draft";
import { LogStep, ModeStep, RecordingStep, StartupStep } from "./steps";

const STEPS = ["Server", "Recording", "Game log", "Start-up"] as const;

/** First run: one question per step, then the settings are saved and the agent starts. */
export function SetupPage({ state }: { state: DesktopState }) {
  const [draft, setDraft] = useState<Draft>(() => draftFrom(state));
  const [step, setStep] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  const change = (patch: Partial<Draft>) => {
    setDraft((current) => ({ ...current, ...patch }));
    setError(null);
  };
  const last = step === STEPS.length - 1;

  async function finish() {
    const problem = draftProblem(draft);
    if (problem !== null) {
      setError(problem);
      return;
    }
    setSaving(true);
    try {
      queryClient.setQueryData(DESKTOP_STATE, await saveSettings(toSave(draft)));
      await navigate("/");
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : String(failure));
    } finally {
      setSaving(false);
    }
  }

  function next() {
    if (step === 0 && draft.mode === "remote" && draftProblem(draft) !== null) {
      setError(draftProblem(draft));
      return;
    }
    setStep(step + 1);
  }

  return (
    <section className="setup">
      <div>
        <h1>Welcome to Replay Studio</h1>
        <p className="muted">
          Step {step + 1} of {STEPS.length}: {STEPS[step]}
        </p>
      </div>
      {state.settings_error !== null && (
        <p role="alert" className="error">
          The saved settings could not be read and will be replaced: {state.settings_error}
        </p>
      )}
      {step === 0 && <ModeStep draft={draft} change={change} token={state.token} />}
      {step === 1 && <RecordingStep draft={draft} change={change} />}
      {step === 2 && (
        <LogStep draft={draft} change={change} found={state.detected.player_log_exists} />
      )}
      {step === 3 && <StartupStep draft={draft} change={change} />}
      {error !== null && (
        <p role="alert" className="error">
          {error}
        </p>
      )}
      <div className="actions">
        {step > 0 && (
          <button
            type="button"
            className="secondary"
            onClick={() => {
              setStep(step - 1);
            }}
          >
            Back
          </button>
        )}
        {last ? (
          <button type="button" disabled={saving} onClick={() => void finish()}>
            {saving ? "Starting" : "Finish"}
          </button>
        ) : (
          <button type="button" onClick={next}>
            Next
          </button>
        )}
      </div>
    </section>
  );
}
