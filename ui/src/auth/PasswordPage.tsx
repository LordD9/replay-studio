import { type SubmitEvent, useState } from "react";
import { changePassword } from "../api/client";
import { useI18n } from "../i18n";
import { Button, Card, Input, Message, useToast } from "../primitives";
import { failureText } from "./failure";
import { NewPasswordFields } from "./NewPasswordFields";
import { newPasswordProblem } from "./rules";

export function PasswordPage() {
  const { m, locale } = useI18n();
  const toast = useToast();
  const [current, setCurrent] = useState("");
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function submit(event: SubmitEvent<HTMLElement>) {
    event.preventDefault();
    const problem = newPasswordProblem(password, confirm);
    if (problem !== null) {
      setError(m.auth.problem[problem]);
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await changePassword(current, password);
      setCurrent("");
      setPassword("");
      setConfirm("");
      toast(m.password.done);
    } catch (failure) {
      setError(failureText(failure, m, locale, { 401: m.password.wrong }));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="page-form">
      <div className="page-head">
        <h1>{m.password.title}</h1>
      </div>
      <Card as="form" onSubmit={(e) => void submit(e)}>
        <p className="muted">{m.password.hint}</p>
        <Input
          label={m.password.current}
          type="password"
          autoComplete="current-password"
          value={current}
          onChange={(event) => {
            setCurrent(event.target.value);
          }}
        />
        <NewPasswordFields
          label={m.auth.newPassword}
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
          <Button type="submit" disabled={busy}>
            {busy ? m.password.submitting : m.password.submit}
          </Button>
        </div>
      </Card>
    </section>
  );
}
