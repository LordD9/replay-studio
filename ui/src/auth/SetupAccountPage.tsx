import { useQueryClient } from "@tanstack/react-query";
import { type SubmitEvent, useState } from "react";
import { useNavigate } from "react-router";
import { ApiError, setUp } from "../api/client";
import { AUTH_STATE, signedIn } from "../api/queries";
import { useI18n } from "../i18n";
import { Button, Card, Input, Message } from "../primitives";
import { failureText } from "./failure";
import { NewPasswordFields } from "./NewPasswordFields";
import { newPasswordProblem, USERNAME_MAX } from "./rules";
import { paths } from "../paths";

/** First run of a server: the bootstrap token creates the admin account and logs it in. */
export function SetupAccountPage() {
  const { m, locale } = useI18n();
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  const [bootstrap, setBootstrap] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [taken, setTaken] = useState(false);
  const [busy, setBusy] = useState(false);

  async function submit(event: SubmitEvent<HTMLElement>) {
    event.preventDefault();
    const problem = newPasswordProblem(password, confirm);
    if (username.trim() === "") {
      setError(m.auth.problem.username);
      return;
    }
    if (problem !== null) {
      setError(m.auth.problem[problem]);
      return;
    }
    setBusy(true);
    setError(null);
    try {
      signedIn(queryClient, await setUp(bootstrap.trim(), { username: username.trim(), password }));
      await navigate(paths.matches, { replace: true });
    } catch (failure) {
      setTaken(failure instanceof ApiError && failure.status === 409);
      setError(
        failureText(failure, m, locale, {
          401: m.setup.refused,
          403: m.setup.noBootstrap,
          409: m.setup.taken,
        }),
      );
    } finally {
      setBusy(false);
    }
  }

  return (
    <Card as="form" className="auth-card" onSubmit={(e) => void submit(e)}>
      <div className="auth-head">
        <h1>{m.setup.title}</h1>
        <p className="muted">{m.setup.hint}</p>
      </div>
      <Input
        label={m.setup.bootstrap}
        type="password"
        autoComplete="off"
        hint={m.setup.bootstrapHint(<code>{"REPLAY_STUDIO_TOKEN"}</code>)}
        value={bootstrap}
        onChange={(event) => {
          setBootstrap(event.target.value);
        }}
      />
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
      <NewPasswordFields
        label={m.auth.password}
        confirmLabel={m.auth.confirmPassword}
        password={password}
        confirm={confirm}
        onPassword={setPassword}
        onConfirm={setConfirm}
      />
      {error !== null && (
        <Message tone="critical" role="alert">
          {error}
        </Message>
      )}
      <div className="actions">
        {taken && (
          <Button
            variant="secondary"
            onClick={() => {
              void queryClient.invalidateQueries({ queryKey: AUTH_STATE });
            }}
          >
            {m.setup.toLogin}
          </Button>
        )}
        <Button type="submit" disabled={busy}>
          {busy ? m.setup.submitting : m.setup.submit}
        </Button>
      </div>
    </Card>
  );
}
