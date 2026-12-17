import { useQueryClient } from "@tanstack/react-query";
import { type SubmitEvent, useState } from "react";
import { getToken, setToken } from "../api/token";
import { useI18n } from "../i18n";
import { Button, Card, Input, Message } from "../primitives";

export function TokenPrompt() {
  const { m } = useI18n();
  const queryClient = useQueryClient();
  const [value, setValue] = useState("");
  const refused = getToken() !== null;

  function submit(event: SubmitEvent<HTMLElement>) {
    event.preventDefault();
    const token = value.trim();
    if (token === "") {
      return;
    }
    setToken(token);
    setValue("");
    void queryClient.invalidateQueries();
  }

  return (
    <Card as="form" tone="accent" className="token-prompt" onSubmit={submit}>
      <h2>{m.auth.title}</h2>
      <p className="muted">{m.auth.body(<code>{"REPLAY_STUDIO_TOKEN"}</code>)}</p>
      {refused && (
        <Message tone="critical" role="alert">
          {m.auth.refused}
        </Message>
      )}
      <Input
        label={m.auth.token}
        type="password"
        autoComplete="off"
        value={value}
        onChange={(event) => {
          setValue(event.target.value);
        }}
      />
      <div className="actions">
        <Button type="submit">{m.auth.save}</Button>
      </div>
    </Card>
  );
}
