import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import type { Pick } from "../api/generated/Pick";
import type { TokenSource } from "../api/generated/TokenSource";
import { useI18n } from "../i18n";
import { Button, Card, Choice, Input, Message, Toggle } from "../primitives";
import { checkNvidia, pickPath, testConnection } from "./api";
import { connectionVerdict, type Verdict } from "./connection";
import { type Draft, isServerUrl } from "./draft";

export interface StepProps {
  draft: Draft;
  change: (patch: Partial<Draft>) => void;
}

export function ModeStep({ draft, change, token }: StepProps & { token: TokenSource }) {
  const { m } = useI18n();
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
      setVerdict(connectionVerdict(result, m));
    } catch (error) {
      setVerdict({ ok: false, text: error instanceof Error ? error.message : String(error) });
    } finally {
      setTesting(false);
    }
  }

  return (
    <Card className="step">
      <h2>{m.mode.title}</h2>
      <div className="choices">
        <Choice
          name="mode"
          title={m.mode.local}
          description={m.mode.localHint}
          checked={draft.mode === "all_in_one"}
          onSelect={() => {
            change({ mode: "all_in_one" });
          }}
        />
        <Choice
          name="mode"
          title={m.mode.remote}
          description={m.mode.remoteHint}
          checked={draft.mode === "remote"}
          onSelect={() => {
            change({ mode: "remote" });
          }}
        />
      </div>
      {draft.mode === "remote" && (
        <div className="fields">
          <Input
            label={m.mode.address}
            type="url"
            placeholder={m.mode.addressExample}
            value={draft.url}
            onChange={(event) => {
              change({ url: event.target.value });
              setVerdict(null);
            }}
          />
          <Input
            label={m.mode.token}
            type="password"
            autoComplete="off"
            placeholder={token === "none" ? m.mode.tokenNone : m.mode.tokenSaved}
            hint={
              token === "environment"
                ? `${m.mode.tokenHint} ${m.mode.tokenEnvironment}`
                : m.mode.tokenHint
            }
            value={draft.token}
            onChange={(event) => {
              change({ token: event.target.value });
              setVerdict(null);
            }}
          />
          <div className="actions actions-start">
            <Button
              variant="secondary"
              disabled={testing || !isServerUrl(draft.url)}
              onClick={() => void test()}
            >
              {testing ? m.mode.testing : m.mode.test}
            </Button>
          </div>
          {testing && (
            <Message tone="muted" role="status">
              {m.mode.waiting}
            </Message>
          )}
          {verdict !== null && (
            <Message tone={verdict.ok ? "good" : "critical"} role="status">
              {verdict.text}
            </Message>
          )}
        </div>
      )}
    </Card>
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
  const { m } = useI18n();
  return (
    <Input
      label={label}
      type="text"
      className="input-path"
      value={value}
      onChange={(event) => {
        onChange(event.target.value);
      }}
      action={
        <Button
          variant="secondary"
          onClick={() =>
            void pickPath(what).then((path) => {
              if (path !== null) {
                onChange(path);
              }
            })
          }
        >
          {m.nvidia.browse}
        </Button>
      }
    />
  );
}

export function RecordingStep({ draft, change }: StepProps) {
  const { m } = useI18n();
  const nvidia = useQuery({ queryKey: ["desktop", "nvidia"], queryFn: checkNvidia, retry: false });

  return (
    <Card className="step">
      <h2>{m.nvidia.title}</h2>
      <Toggle
        label={m.nvidia.record}
        checked={draft.recording}
        onChange={(recording) => {
          change({ recording });
        }}
      />
      {nvidia.isPending && <Message tone="muted">{m.nvidia.looking}</Message>}
      {nvidia.data?.reachable === true && (
        <Message tone="good" role="status">
          {m.nvidia.ready}
        </Message>
      )}
      {(nvidia.isError || nvidia.data?.reachable === false) && (
        <Card as="div" tone="warn" className="notice" role="status">
          <p>
            <strong>{m.nvidia.silent}</strong> {m.nvidia.silentHint}
          </p>
          <ol>
            {m.nvidia.howTo.map((line) => (
              <li key={line}>{line}</li>
            ))}
          </ol>
          <p className="muted">{m.nvidia.withoutIt}</p>
          <Button variant="secondary" size="sm" onClick={() => void nvidia.refetch()}>
            {m.nvidia.checkAgain}
          </Button>
        </Card>
      )}
      <PathField
        label={m.nvidia.gallery}
        value={draft.gallery}
        what="gallery"
        onChange={(gallery) => {
          change({ gallery });
        }}
      />
    </Card>
  );
}

export function LogStep({ draft, change, found }: StepProps & { found: boolean }) {
  const { m } = useI18n();
  return (
    <Card className="step">
      <h2>{m.log.title}</h2>
      <p className="muted">{m.log.hint}</p>
      <PathField
        label={m.log.label}
        value={draft.playerLog}
        what="player_log"
        onChange={(playerLog) => {
          change({ playerLog });
        }}
      />
      {found ? (
        <Message tone="good">{m.log.found}</Message>
      ) : (
        <Message tone="muted">{m.log.missing}</Message>
      )}
    </Card>
  );
}

export function StartupStep({ draft, change }: StepProps) {
  const { m } = useI18n();
  return (
    <Card className="step">
      <h2>{m.startup.title}</h2>
      <Toggle
        label={m.startup.launch}
        description={m.startup.launchHint}
        checked={draft.launchAtLogin}
        onChange={(launchAtLogin) => {
          change({ launchAtLogin });
        }}
      />
    </Card>
  );
}
