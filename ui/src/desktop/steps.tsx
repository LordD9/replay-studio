import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import type { Pick } from "../api/generated/Pick";
import type { TokenSource } from "../api/generated/TokenSource";
import { checkNvidia, pickPath, testConnection } from "./api";
import { connectionVerdict, type Verdict } from "./connection";
import { type Draft, isServerUrl } from "./draft";

export interface StepProps {
  draft: Draft;
  change: (patch: Partial<Draft>) => void;
}

export function ModeStep({ draft, change, token }: StepProps & { token: TokenSource }) {
  const [verdict, setVerdict] = useState<Verdict | null>(null);
  const [testing, setTesting] = useState(false);

  async function test() {
    setTesting(true);
    setVerdict(null);
    try {
      const typed = draft.token.trim();
      const result = await testConnection(
        typed === "" ? { url: draft.url.trim() } : { url: draft.url.trim(), token: typed },
      );
      setVerdict(connectionVerdict(result));
    } catch (error) {
      setVerdict({ ok: false, text: error instanceof Error ? error.message : String(error) });
    } finally {
      setTesting(false);
    }
  }

  return (
    <fieldset className="panel step">
      <legend>Where should your matches live?</legend>
      <label className="choice">
        <input
          type="radio"
          name="mode"
          checked={draft.mode === "all_in_one"}
          onChange={() => {
            change({ mode: "all_in_one" });
          }}
        />
        <span>
          <strong>On this PC</strong>
          <span className="muted"> Everything runs here. Best for a single player.</span>
        </span>
      </label>
      <label className="choice">
        <input
          type="radio"
          name="mode"
          checked={draft.mode === "remote"}
          onChange={() => {
            change({ mode: "remote" });
          }}
        />
        <span>
          <strong>On my home server</strong>
          <span className="muted">
            {" "}
            This PC records and uploads. The Replay Studio server keeps the matches.
          </span>
        </span>
      </label>
      {draft.mode === "remote" && (
        <div className="fields">
          <label>
            Server address
            <input
              type="url"
              placeholder="http://homeserver:17420"
              value={draft.url}
              onChange={(event) => {
                change({ url: event.target.value });
                setVerdict(null);
              }}
            />
          </label>
          <label>
            Token
            <input
              type="password"
              autoComplete="off"
              placeholder={
                token === "none"
                  ? "REPLAY_STUDIO_TOKEN of the server"
                  : "Saved. Type to replace it."
              }
              value={draft.token}
              onChange={(event) => {
                change({ token: event.target.value });
                setVerdict(null);
              }}
            />
          </label>
          <p className="muted hint">
            The token is kept in Windows Credential Manager, never in a file.
            {token === "environment" && " REPLAY_STUDIO_TOKEN is set on this PC and overrides it."}
          </p>
          <div className="actions">
            <button
              type="button"
              className="secondary"
              disabled={testing || !isServerUrl(draft.url)}
              onClick={() => void test()}
            >
              {testing ? "Testing" : "Test connection"}
            </button>
          </div>
          {testing && (
            <p className="muted" role="status">
              Waiting for the server. A home server that sleeps can take up to 2 minutes to wake.
            </p>
          )}
          {verdict !== null && (
            <p role="status" className={verdict.ok ? "good" : "error"}>
              {verdict.text}
            </p>
          )}
        </div>
      )}
    </fieldset>
  );
}

function PathField({
  label,
  value,
  what,
  onChange,
}: {
  label: string;
  value: string;
  what: Pick;
  onChange: (path: string) => void;
}) {
  return (
    <label>
      {label}
      <span className="path-field">
        <input
          type="text"
          value={value}
          onChange={(event) => {
            onChange(event.target.value);
          }}
        />
        <button
          type="button"
          className="secondary"
          onClick={() =>
            void pickPath(what).then((path) => {
              if (path !== null) {
                onChange(path);
              }
            })
          }
        >
          Browse
        </button>
      </span>
    </label>
  );
}

export function RecordingStep({ draft, change }: StepProps) {
  const nvidia = useQuery({ queryKey: ["desktop", "nvidia"], queryFn: checkNvidia, retry: false });

  return (
    <fieldset className="panel step">
      <legend>Recording with NVIDIA App</legend>
      <label className="choice">
        <input
          type="checkbox"
          checked={draft.recording}
          onChange={(event) => {
            change({ recording: event.target.checked });
          }}
        />
        <span>Record my PvP matches</span>
      </label>
      {nvidia.isPending && <p className="muted">Looking for NVIDIA App</p>}
      {nvidia.data?.reachable === true && (
        <p className="good" role="status">
          NVIDIA App is ready to record.
        </p>
      )}
      {(nvidia.isError || nvidia.data?.reachable === false) && (
        <div className="notice" role="status">
          <p>
            <strong>NVIDIA App does not answer.</strong> Replay Studio starts and stops its
            recording for you. Turn this on once:
          </p>
          <ol>
            <li>Open NVIDIA App and its Settings.</li>
            <li>Under Features, turn on the In-Game Overlay.</li>
            <li>Turn on MCP server access.</li>
          </ol>
          <p className="muted">Without it, matches are still uploaded, without video.</p>
          <button type="button" className="secondary" onClick={() => void nvidia.refetch()}>
            Check again
          </button>
        </div>
      )}
      <PathField
        label="Folder where NVIDIA App saves recordings"
        value={draft.gallery}
        what="gallery"
        onChange={(gallery) => {
          change({ gallery });
        }}
      />
    </fieldset>
  );
}

export function LogStep({ draft, change, found }: StepProps & { found: boolean }) {
  return (
    <fieldset className="panel step">
      <legend>Dawn of War IV log</legend>
      <p className="muted">
        Replay Studio reads the matches from the log the game writes. Nothing touches the game.
      </p>
      <PathField
        label="Player.log"
        value={draft.playerLog}
        what="player_log"
        onChange={(playerLog) => {
          change({ playerLog });
        }}
      />
      {found ? (
        <p className="good">Found the game log.</p>
      ) : (
        <p className="muted">
          No log there yet. The game writes it at its first launch, so this is fine on a new PC.
        </p>
      )}
    </fieldset>
  );
}

export function StartupStep({ draft, change }: StepProps) {
  return (
    <fieldset className="panel step">
      <legend>Start with Windows</legend>
      <label className="choice">
        <input
          type="checkbox"
          checked={draft.launchAtLogin}
          onChange={(event) => {
            change({ launchAtLogin: event.target.checked });
          }}
        />
        <span>
          Launch Replay Studio when I log in
          <span className="muted"> It waits in the tray and records when a match starts.</span>
        </span>
      </label>
    </fieldset>
  );
}
