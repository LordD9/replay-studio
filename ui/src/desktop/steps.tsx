import { useQuery, useQueryClient } from "@tanstack/react-query";
import { type SubmitEvent, useId, useState } from "react";
import type { Game } from "../api/generated/Game";
import type { Pick } from "../api/generated/Pick";
import type { PickupMiss } from "../api/generated/PickupMiss";
import type { TokenSource } from "../api/generated/TokenSource";
import { AUTH_STATE } from "../api/queries";
import { USERNAME_MAX } from "../auth/rules";
import { GamesPicker } from "../components/GamesPicker";
import { useI18n } from "../i18n";
import { Button, Card, Choice, Disclosure, Input, Message, Toggle } from "../primitives";
import {
  checkNvidia,
  DESKTOP_STATE,
  pair,
  pickPath,
  testConnection,
  UNSET_TOKEN_COMMAND,
  useLogExists,
} from "./api";
import { connectionVerdict, pairingVerdict, type Verdict } from "./connection";
import { type Draft, isServerUrl } from "./draft";

export interface StepProps {
  draft: Draft;
  change: (patch: Partial<Draft>) => void;
}

type Check = "connect" | "test";
type Answer = Verdict & { kind: Check };

/** The answer to Connect or Test, under the button that asked. */
function Feedback({
  kind,
  busy,
  verdict,
}: {
  kind: Check;
  busy: Check | null;
  verdict: Answer | null;
}) {
  const { m } = useI18n();
  if (busy === kind) {
    return (
      <Message tone="muted" role="status">
        {m.mode.waiting}
      </Message>
    );
  }
  if (verdict?.kind !== kind) {
    return null;
  }
  return (
    <Message tone={verdict.ok ? "good" : "critical"} role="status">
      {verdict.text}
    </Message>
  );
}

/** Remote mode signs in once: the app gets a device token and keeps it, never the password. */
export function ModeStep({ draft, change, token }: StepProps & { token: TokenSource }) {
  const { m, locale } = useI18n();
  const queryClient = useQueryClient();
  const signInId = useId();
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [device, setDevice] = useState("");
  const [verdict, setVerdict] = useState<Answer | null>(null);
  const [busy, setBusy] = useState<Check | null>(null);
  const [editing, setEditing] = useState(false);
  const connected = draft.hasToken && !editing;
  const url = draft.url.trim();
  const canConnect =
    isServerUrl(url) && username.trim() !== "" && password !== "" && device.trim() !== "";

  async function run(kind: Check, action: () => Promise<Verdict>) {
    setBusy(kind);
    setVerdict(null);
    try {
      setVerdict({ kind, ...(await action()) });
    } catch (error) {
      setVerdict({ kind, ok: false, text: error instanceof Error ? error.message : String(error) });
    } finally {
      setBusy(null);
    }
  }

  function connect(event: SubmitEvent<HTMLElement>) {
    event.preventDefault();
    if (!canConnect) {
      return;
    }
    void run("connect", async () => {
      const pairing = await pair({
        url,
        username: username.trim(),
        password,
        device_name: device.trim(),
      });
      if (pairing.result === "paired") {
        setPassword("");
        setEditing(false);
        change({ hasToken: true, token: "" });
        await queryClient.invalidateQueries({ queryKey: DESKTOP_STATE });
        await queryClient.invalidateQueries({ queryKey: AUTH_STATE });
      }
      return pairingVerdict(pairing, m, locale);
    });
  }

  function test() {
    void run("test", async () => {
      const typed = draft.token.trim();
      return connectionVerdict(
        await testConnection(typed === "" ? { url } : { url, token: typed }),
        m,
      );
    });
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
              setEditing(true);
            }}
          />
          {token === "environment" ? (
            <Message tone="warn" role="status">
              {m.mode.environment(<code>{UNSET_TOKEN_COMMAND}</code>)}
            </Message>
          ) : connected ? (
            <div className="fields">
              <Message tone="good" role="status">
                {verdict?.kind === "connect" && verdict.ok ? verdict.text : m.mode.connected}
              </Message>
              <div className="actions actions-start">
                <Button
                  variant="secondary"
                  onClick={() => {
                    setEditing(true);
                    setVerdict(null);
                  }}
                >
                  {m.auth.desktopFix}
                </Button>
              </div>
            </div>
          ) : (
            <form className="fields sign-in" aria-labelledby={signInId} onSubmit={connect}>
              <div className="sign-in-head">
                <h3 id={signInId}>{m.mode.signIn}</h3>
                <p className="muted">{m.mode.signInHint}</p>
              </div>
              <Input
                label={m.auth.username}
                autoComplete="username"
                autoCapitalize="none"
                spellCheck={false}
                maxLength={USERNAME_MAX}
                value={username}
                onChange={(event) => {
                  setUsername(event.target.value);
                }}
              />
              <Input
                label={m.auth.password}
                type="password"
                autoComplete="current-password"
                value={password}
                onChange={(event) => {
                  setPassword(event.target.value);
                }}
              />
              <Input
                label={m.mode.device}
                placeholder={m.mode.deviceExample}
                hint={m.mode.deviceHint}
                maxLength={USERNAME_MAX}
                value={device}
                onChange={(event) => {
                  setDevice(event.target.value);
                }}
              />
              <div className="actions actions-start">
                <Button type="submit" variant="secondary" disabled={busy !== null || !canConnect}>
                  {busy === "connect" ? m.mode.connecting : m.mode.connect}
                </Button>
              </div>
              <Feedback kind="connect" busy={busy} verdict={verdict} />
            </form>
          )}
          <Disclosure className="advanced" summary={m.mode.advanced}>
            <div className="fields">
              <p className="muted">{m.mode.advancedHint}</p>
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
                  disabled={busy !== null || !isServerUrl(url)}
                  onClick={test}
                >
                  {busy === "test" ? m.mode.testing : m.mode.test}
                </Button>
              </div>
              <Feedback kind="test" busy={busy} verdict={verdict} />
            </div>
          </Disclosure>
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

/** `missed` is the last recording the agent did not find, in the settings only. */
export function RecordingStep({
  draft,
  change,
  missed = null,
}: StepProps & { missed?: PickupMiss | null }) {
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
      {missed !== null && (
        <Message tone="warn" role="status">
          {m.nvidia.missed(<code>{missed.gallery}</code>)}
        </Message>
      )}
    </Card>
  );
}

/** What the "browse" button of each game's log asks the OS for. */
const LOG_PICK: Partial<Record<Game, Pick>> = { dow4: "player_log", wow: "wow_logs" };

/** The games played on this PC. At least one, since the Studio has nothing to watch without one. */
export function GamesStep({ draft, change }: StepProps) {
  const { m } = useI18n();
  return (
    <Card className="step">
      <h2>{m.games.title}</h2>
      <p className="muted">{m.games.hint}</p>
      <GamesPicker
        games={draft.games}
        onChange={(games) => {
          change({ games });
        }}
      />
    </Card>
  );
}

/** One card for the log of each game enabled on this PC. */
export function LogStep({ draft, change }: StepProps) {
  const { m } = useI18n();
  return (
    <>
      {draft.games.map((game) => {
        const pick = LOG_PICK[game];
        if (pick === undefined) {
          return (
            <Card key={game} className="step">
              <h2>{m.log[game].title}</h2>
              <p className="muted">{m.log[game].hint}</p>
              <Message tone="good">{m.log[game].found}</Message>
            </Card>
          );
        }
        return <LogCard key={game} game={game} pick={pick} draft={draft} change={change} />;
      })}
    </>
  );
}

function LogCard({ game, pick, draft, change }: StepProps & { game: Game; pick: Pick }) {
  const { m } = useI18n();
  const exists = useLogExists(draft.logs[game]);
  return (
    <Card className="step">
      <h2>{m.log[game].title}</h2>
      <p className="muted">{m.log[game].hint}</p>
      <PathField
        label={m.log[game].label}
        value={draft.logs[game]}
        what={pick}
        onChange={(path) => {
          change({ logs: { ...draft.logs, [game]: path } });
        }}
      />
      {exists ? (
        <Message tone="good">{m.log[game].found}</Message>
      ) : (
        <Message tone="muted">{m.log[game].missing}</Message>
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
