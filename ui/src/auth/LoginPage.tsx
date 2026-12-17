import { useQueryClient } from "@tanstack/react-query";
import { type SubmitEvent, useState } from "react";
import { useNavigate, useSearchParams } from "react-router";
import { logIn } from "../api/client";
import { signedIn } from "../api/queries";
import { useI18n } from "../i18n";
import { Button, Card, Input, Message } from "../primitives";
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
    <Card as="form" tone="accent" className="auth-card" onSubmit={(e) => void submit(e)}>
      <div className="auth-head">
        <h1>{m.login.title}</h1>
        <p className="muted">{m.login.hint}</p>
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
      <p className="auth-foot">{m.login.forgot(<code>{"replay-studio reset-password"}</code>)}</p>
    </Card>
  );
}
