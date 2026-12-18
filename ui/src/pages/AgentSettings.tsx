import { useQueryClient } from "@tanstack/react-query";
import { type SubmitEvent, useState } from "react";
import { removeAgent, saveAgent } from "../api/client";
import type { AgentConfig } from "../api/generated/AgentConfig";
import { AGENT, useAgent } from "../api/queries";
import { failureText } from "../auth/failure";
import { QueryView } from "../components/QueryView";
import { useI18n } from "../i18n";
import { Button, Card, Input, Message, Skeleton, useToast } from "../primitives";

function AgentForm({ current }: { current: AgentConfig | null }) {
  const { m, locale } = useI18n();
  const toast = useToast();
  const queryClient = useQueryClient();
  const [url, setUrl] = useState(current?.url ?? "");
  const [model, setModel] = useState(current?.model ?? "");
  const [token, setToken] = useState("");
  const [busy, setBusy] = useState<"saving" | "removing" | null>(null);
  const [error, setError] = useState<string | null>(null);
  const refused = { 403: m.agent.forbidden, 422: m.agent.invalid };

  async function run(work: () => Promise<void>, step: "saving" | "removing") {
    setBusy(step);
    setError(null);
    try {
      await work();
    } catch (failure) {
      setError(failureText(failure, m, locale, refused));
    } finally {
      setBusy(null);
    }
  }

  async function save(event: SubmitEvent<HTMLElement>) {
    event.preventDefault();
    await run(async () => {
      const saved = await saveAgent({
        url: url.trim(),
        model: model.trim(),
        ...(token === "" ? {} : { token }),
      });
      queryClient.setQueryData(AGENT, saved);
      setUrl(saved.url);
      setModel(saved.model);
      setToken("");
      toast(m.agent.saved);
    }, "saving");
  }

  async function remove() {
    await run(async () => {
      await removeAgent();
      queryClient.setQueryData(AGENT, null);
      setUrl("");
      setModel("");
      setToken("");
      toast(m.agent.removed);
    }, "removing");
  }

  return (
    <Card as="form" onSubmit={(event) => void save(event)}>
      <h2>{m.agent.title}</h2>
      <p className="muted">{m.agent.hint}</p>
      <Input
        label={m.agent.url}
        type="url"
        required
        placeholder={m.agent.urlExample}
        value={url}
        onChange={(event) => {
          setUrl(event.target.value);
        }}
      />
      <Input
        label={m.agent.model}
        required
        placeholder={m.agent.modelExample}
        value={model}
        onChange={(event) => {
          setModel(event.target.value);
        }}
      />
      <Input
        label={m.agent.token}
        type="password"
        autoComplete="off"
        placeholder={current?.token_set === true ? m.agent.tokenStored : m.agent.tokenNone}
        value={token}
        onChange={(event) => {
          setToken(event.target.value);
        }}
      />
      {error !== null && (
        <Message tone="critical" role="alert">
          {error}
        </Message>
      )}
      <div className="actions">
        <Button type="submit" disabled={busy !== null}>
          {busy === "saving" ? m.agent.saving : m.agent.save}
        </Button>
        {current !== null && (
          <Button variant="danger" disabled={busy !== null} onClick={() => void remove()}>
            {busy === "removing" ? m.agent.removing : m.agent.remove}
          </Button>
        )}
      </div>
    </Card>
  );
}

/** Where the server sends its analysis requests. Only a signed-in person can change it. */
export function AgentSettings() {
  const agent = useAgent();
  return (
    <QueryView
      query={agent}
      loading={
        <Card>
          <Skeleton shape="block" />
        </Card>
      }
    >
      {(current) => <AgentForm current={current} />}
    </QueryView>
  );
}
