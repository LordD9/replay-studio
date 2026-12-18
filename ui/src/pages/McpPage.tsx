import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { Link } from "react-router";
import type { NewDevice } from "../api/generated/NewDevice";
import type { TokenSource } from "../api/generated/TokenSource";
import { DEVICES, useAuthState } from "../api/queries";
import { AddDevice, NewToken } from "../auth/DevicesPage";
import { QueryView } from "../components/QueryView";
import { isDesktop, useDesktopState } from "../desktop/api";
import { paths } from "../paths";
import { useI18n } from "../i18n";
import { Button, Card, Input, Loading, Message, Skeleton, Tabs, useToast } from "../primitives";
import { AgentSettings } from "./AgentSettings";
import {
  browserTarget,
  type Client,
  localTarget,
  type McpTarget,
  remoteTarget,
  snippet,
} from "./mcp";

function useCopy() {
  const { m } = useI18n();
  const toast = useToast();
  return async (text: string) => {
    try {
      await navigator.clipboard.writeText(text);
      toast(m.mcp.copied);
    } catch {
      toast(m.devices.token.copyFailed, "critical");
    }
  };
}

function Snippet({ text }: { text: string }) {
  const { m } = useI18n();
  const copy = useCopy();
  return (
    <div className="snippet">
      <pre>{text}</pre>
      <Button
        variant="secondary"
        size="sm"
        aria-label={m.mcp.copySnippet}
        onClick={() => void copy(text)}
      >
        {m.mcp.copy}
      </Button>
    </div>
  );
}

function ClientTabs({ url, bearer }: { url: string; bearer: string | null }) {
  const { m } = useI18n();
  const tab = (id: Client, label: string, intro: string) => ({
    id,
    label,
    panel: (
      <>
        <p className="muted">{intro}</p>
        <Snippet text={snippet(id, url, bearer)} />
      </>
    ),
  });
  return (
    <Tabs
      label={m.mcp.clients}
      tabs={[
        tab("claude", m.mcp.claude, m.mcp.claudeIntro),
        tab("hermes", m.mcp.hermes, m.mcp.hermesIntro),
        tab("antigravity", m.mcp.antigravity, m.mcp.antigravityIntro),
        tab("other", m.mcp.other, m.mcp.otherIntro),
      ]}
    />
  );
}

function MakeToken({
  created,
  onCreated,
  onDone,
}: {
  created: NewDevice | null;
  onCreated: (created: NewDevice) => void;
  onDone: () => void;
}) {
  const { m } = useI18n();
  return (
    <>
      {created === null ? (
        <AddDevice
          title={m.mcp.createTitle}
          hint={m.mcp.createHint}
          initialName={m.mcp.nameExample}
          onCreated={onCreated}
        />
      ) : (
        <NewToken created={created} onDone={onDone} />
      )}
      <p>
        <Link to={paths.devices}>{m.mcp.manage}</Link>
      </p>
    </>
  );
}

function McpView({ target }: { target: McpTarget }) {
  const { m } = useI18n();
  const copy = useCopy();
  const queryClient = useQueryClient();
  const [created, setCreated] = useState<NewDevice | null>(null);
  const bearer = target.kind === "open" ? null : (created?.token ?? m.mcp.tokenPlaceholder);

  return (
    <section className="page-form">
      <div className="page-head">
        <h1>{m.mcp.title}</h1>
      </div>
      <p className="muted">{m.mcp.hint}</p>
      <Input
        label={m.mcp.url}
        readOnly
        className="input-token"
        value={target.url}
        onFocus={(event) => {
          event.target.select();
        }}
        action={
          <Button
            variant="secondary"
            aria-label={m.mcp.copyUrl}
            onClick={() => void copy(target.url)}
          >
            {m.mcp.copy}
          </Button>
        }
      />
      {target.kind === "open" ? (
        <Message tone="info">{m.mcp.open}</Message>
      ) : target.createAt === null ? (
        <MakeToken
          created={created}
          onCreated={(next) => {
            setCreated(next);
            void queryClient.invalidateQueries({ queryKey: DEVICES });
          }}
          onDone={() => {
            setCreated(null);
          }}
        />
      ) : (
        <Message tone="muted">{m.mcp.createElsewhere(<code>{target.createAt}</code>)}</Message>
      )}
      <Card>
        <h2>{m.mcp.setupTitle}</h2>
        <ClientTabs url={target.url} bearer={bearer} />
        {bearer === m.mcp.tokenPlaceholder && <p className="muted">{m.mcp.replaceToken}</p>}
        <p>{m.mcp.ask}</p>
      </Card>
      {!isDesktop() && <AgentSettings />}
    </section>
  );
}

function McpLoading() {
  return (
    <Loading className="page-form">
      <Skeleton shape="title" width={50} />
      <Card>
        <Skeleton shape="block" />
      </Card>
    </Loading>
  );
}

function LocalMcp({ token }: { token: TokenSource }) {
  const auth = useAuthState();
  return (
    <QueryView query={auth} loading={<McpLoading />}>
      {(state) => <McpView target={localTarget(token, state)} />}
    </QueryView>
  );
}

function DesktopMcp() {
  const state = useDesktopState(true);
  return (
    <QueryView query={state} loading={<McpLoading />}>
      {({ settings, token }) =>
        settings === null ? null : settings.mode.kind === "remote" ? (
          <McpView target={remoteTarget(settings.mode.url)} />
        ) : (
          <LocalMcp token={token} />
        )
      }
    </QueryView>
  );
}

export function McpPage() {
  return isDesktop() ? <DesktopMcp /> : <McpView target={browserTarget(window.location.origin)} />;
}
