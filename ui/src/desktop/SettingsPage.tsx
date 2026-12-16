import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import type { DesktopState } from "../api/generated/DesktopState";
import { DESKTOP_STATE, saveSettings } from "./api";
import { type Draft, draftFrom, draftProblem, toSave } from "./draft";
import { LogStep, ModeStep, RecordingStep, StartupStep } from "./steps";

/** Every wizard question on one page. Saving restarts what changed. */
export function SettingsPage({ state }: { state: DesktopState }) {
  const [draft, setDraft] = useState<Draft>(() => draftFrom(state));
  const [message, setMessage] = useState<{ ok: boolean; text: string } | null>(null);
  const [saving, setSaving] = useState(false);
  const queryClient = useQueryClient();
  const change = (patch: Partial<Draft>) => {
    setDraft((current) => ({ ...current, ...patch }));
    setMessage(null);
  };

  async function save() {
    const problem = draftProblem(draft);
    if (problem !== null) {
      setMessage({ ok: false, text: problem });
      return;
    }
    setSaving(true);
    try {
      queryClient.setQueryData(DESKTOP_STATE, await saveSettings(toSave(draft)));
      await queryClient.invalidateQueries({ queryKey: ["matches"] });
      setDraft((current) => ({ ...current, token: "" }));
      setMessage({ ok: true, text: "Saved." });
    } catch (failure) {
      setMessage({ ok: false, text: failure instanceof Error ? failure.message : String(failure) });
    } finally {
      setSaving(false);
    }
  }

  return (
    <section className="setup">
      <div className="page-head">
        <h1>Settings</h1>
        <span className="muted">Replay Studio {state.version}</span>
      </div>
      {state.error !== null && (
        <p role="alert" className="error">
          {state.error}
        </p>
      )}
      <ModeStep draft={draft} change={change} token={state.token} />
      <RecordingStep draft={draft} change={change} />
      <LogStep draft={draft} change={change} found={state.detected.player_log_exists} />
      <StartupStep draft={draft} change={change} />
      {message !== null && (
        <p role={message.ok ? "status" : "alert"} className={message.ok ? "good" : "error"}>
          {message.text}
        </p>
      )}
      <div className="actions">
        <button type="button" disabled={saving} onClick={() => void save()}>
          {saving ? "Saving" : "Save"}
        </button>
      </div>
    </section>
  );
}
