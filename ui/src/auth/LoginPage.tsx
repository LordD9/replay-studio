import { useQueryClient } from "@tanstack/react-query";
import { type SubmitEvent, useState } from "react";
import { useNavigate, useSearchParams } from "react-router";
import { logIn } from "../api/client";
import { sessionEnded, signedIn } from "../api/queries";
import { useI18n } from "../i18n";
import { Button, Card, Disclosure, Input, Message } from "../primitives";
import { failureText } from "./failure";
import { safeNext, USERNAME_MAX } from "./rules";

export function LoginPage() {
  const { m, locale } = useI18n();
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  const [search] = useSearchParams();
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [ended] = useState(() => sessionEnded(queryClient));

  async function submit(event: SubmitEvent<HTMLElement>) {
    event.preventDefault();
    if (username.trim() === "") {
      setError(m.auth.problem.username);
      return;
    }
    setBusy(true);
    setError(null);
    try {
      signedIn(queryClient, await logIn({ username: username.trim(), password }));
      await navigate(safeNext(search.get("next")), { replace: true });
    } catch (failure) {
      setError(failureText(failure, m, locale, { 401: m.login.wrong }));
      setPassword("");
    } finally {
      setBusy(false);
    }
  }

  return (
    <Card as="form" className="auth-card" onSubmit={(e) => void submit(e)}>
      <div className="auth-head">
        <h1>{m.login.title}</h1>
        <p className="muted">{m.login.hint}</p>
      </div>
      {ended && error === null && (
        <Message tone="info" role="status">
          {m.login.sessionEnded}
        </Message>
      )}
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
      {error !== null && (
        <Message tone="critical" role="alert">
          {error}
        </Message>
      )}
      <div className="actions">
        <Button type="submit" disabled={busy}>
          {busy ? m.login.submitting : m.login.submit}
        </Button>
      </div>
      <Disclosure className="auth-foot" summary={m.login.help}>
        <p>
          {m.login.forgot(
            <code>
              {
                "docker compose exec replay-studio replay-studio reset-password --data-dir /data <username>"
              }
            </code>,
            <code>{"replay-studio reset-password --data-dir <dir> <username>"}</code>,
          )}
        </p>
      </Disclosure>
    </Card>
  );
}
