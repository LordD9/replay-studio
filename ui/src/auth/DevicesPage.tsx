import { useQueryClient } from "@tanstack/react-query";
import { type SubmitEvent, useEffect, useRef, useState } from "react";
import { createDevice, revokeDevice } from "../api/client";
import type { Device } from "../api/generated/Device";
import type { NewDevice } from "../api/generated/NewDevice";
import { DEVICES, useDevices } from "../api/queries";
import { QueryView } from "../components/QueryView";
import { isDesktop } from "../desktop/api";
import { formatSavedAt } from "../format";
import { useI18n } from "../i18n";
import {
  Badge,
  Button,
  Card,
  EmptyState,
  Input,
  Loading,
  Message,
  Num,
  Skeleton,
  useToast,
} from "../primitives";
import { failureText } from "./failure";
import { USERNAME_MAX } from "./rules";

function DevicesLoading() {
  return (
    <Loading className="devices">
      {[0, 1, 2].map((row) => (
        <Skeleton key={row} shape="row" />
      ))}
    </Loading>
  );
}

/** Shown once: the server never gives this token again. */
export function NewToken({ created, onDone }: { created: NewDevice; onDone: () => void }) {
  const { m } = useI18n();
  const toast = useToast();
  const heading = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    heading.current?.focus();
  }, []);

  async function copy() {
    try {
      await navigator.clipboard.writeText(created.token);
      toast(m.devices.token.copied);
    } catch {
      toast(m.devices.token.copyFailed, "critical");
    }
  }

  return (
    <Card tone="warn" className="new-token">
      <h2 ref={heading} tabIndex={-1}>
        {m.devices.token.title(created.device.name)}
      </h2>
      <Message tone="warn" role="alert">
        {m.devices.token.warning}
      </Message>
      <Input
        label={m.devices.token.label}
        readOnly
        className="input-token"
        value={created.token}
        onFocus={(event) => {
          event.target.select();
        }}
        action={<Button onClick={() => void copy()}>{m.devices.token.copy}</Button>}
      />
      <div className="actions">
        <Button variant="secondary" onClick={onDone}>
          {m.devices.token.done}
        </Button>
      </div>
    </Card>
  );
}

export function AddDevice({
  onCreated,
  title,
  hint,
  initialName = "",
}: {
  onCreated: (created: NewDevice) => void;
  title?: string;
  hint?: string;
  initialName?: string;
}) {
  const { m, locale } = useI18n();
  const [name, setName] = useState(initialName);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function submit(event: SubmitEvent<HTMLElement>) {
    event.preventDefault();
    if (name.trim() === "") {
      setError(m.devices.nameMissing);
      return;
    }
    setBusy(true);
    setError(null);
    try {
      onCreated(await createDevice(name.trim()));
      setName(initialName);
    } catch (failure) {
      setError(failureText(failure, m, locale));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Card as="form" onSubmit={(e) => void submit(e)}>
      <h2>{title ?? m.devices.add}</h2>
      <Input
        label={m.devices.name}
        placeholder={m.devices.nameExample}
        hint={hint ?? m.devices.addHint}
        maxLength={USERNAME_MAX}
        value={name}
        onChange={(event) => {
          setName(event.target.value);
          setError(null);
        }}
        action={
          <Button type="submit" disabled={busy}>
            {busy ? m.devices.adding : (title ?? m.devices.add)}
          </Button>
        }
      />
      {error !== null && (
        <Message tone="critical" role="alert">
          {error}
        </Message>
      )}
    </Card>
  );
}

function DeviceRow({ device }: { device: Device }) {
  const { m, locale } = useI18n();
  const toast = useToast();
  const queryClient = useQueryClient();
  const [confirming, setConfirming] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const cancel = useRef<HTMLButtonElement>(null);
  const revokeButton = useRef<HTMLButtonElement>(null);
  const asked = useRef(false);
  useEffect(() => {
    if (confirming) {
      cancel.current?.focus();
    } else if (asked.current) {
      revokeButton.current?.focus();
    }
  }, [confirming]);
  const date = (at: string) => formatSavedAt(at, locale);

  async function revoke() {
    setBusy(true);
    setError(null);
    try {
      await revokeDevice(device.id);
      toast(m.devices.revokedToast(device.name));
      await queryClient.invalidateQueries({ queryKey: DEVICES });
    } catch (failure) {
      setError(failureText(failure, m, locale));
      setBusy(false);
    }
  }

  return (
    <li className="card device">
      <div className="device-text">
        <strong className="device-name">{device.name}</strong>
        <span className="device-meta">
          <Num>{m.devices.created(date(device.created_at))}</Num>
          <Num>
            {device.last_used_at === null
              ? m.devices.neverUsed
              : m.devices.lastUsed(date(device.last_used_at))}
          </Num>
        </span>
      </div>
      {confirming ? (
        <div
          className="device-confirm"
          role="group"
          aria-label={m.devices.revokeNamed(device.name)}
        >
          <p>{m.devices.revokeConfirm(device.name)}</p>
          <div className="actions">
            <Button
              ref={cancel}
              variant="ghost"
              disabled={busy}
              onClick={() => {
                setConfirming(false);
              }}
            >
              {m.devices.cancel}
            </Button>
            <Button variant="danger" disabled={busy} onClick={() => void revoke()}>
              {busy ? m.devices.revoking : m.devices.revokeYes}
            </Button>
          </div>
        </div>
      ) : (
        <Button
          ref={revokeButton}
          variant="secondary"
          size="sm"
          aria-label={m.devices.revokeNamed(device.name)}
          onClick={() => {
            asked.current = true;
            setConfirming(true);
          }}
        >
          {m.devices.revoke}
        </Button>
      )}
      {error !== null && (
        <Message tone="critical" role="alert">
          {error}
        </Message>
      )}
    </li>
  );
}

function DeviceList({ devices }: { devices: Device[] }) {
  const { m, locale } = useI18n();
  const active = devices.filter((d) => d.revoked_at === null);
  const revoked = devices.flatMap((device) =>
    device.revoked_at === null ? [] : [{ device, at: device.revoked_at }],
  );
  return (
    <>
      {active.length === 0 ? (
        <EmptyState icon="list" title={m.devices.emptyTitle}>
          <p>{m.devices.empty}</p>
        </EmptyState>
      ) : (
        <ul className="devices">
          {active.map((device) => (
            <DeviceRow key={device.id} device={device} />
          ))}
        </ul>
      )}
      {revoked.length > 0 && (
        <section className="devices-revoked">
          <h2>{m.devices.revokedTitle}</h2>
          <ul className="devices">
            {revoked.map(({ device, at }) => (
              <li key={device.id} className="card device is-revoked">
                <div className="device-text">
                  <span className="device-name">
                    {device.name} <Badge kind="revoked" />
                  </span>
                  <span className="device-meta">
                    <Num>{m.devices.revokedOn(formatSavedAt(at, locale))}</Num>
                  </span>
                </div>
              </li>
            ))}
          </ul>
        </section>
      )}
    </>
  );
}

export function DevicesPage() {
  const { m } = useI18n();
  const devices = useDevices();
  const queryClient = useQueryClient();
  const [created, setCreated] = useState<NewDevice | null>(null);
  const fromBrowser = !isDesktop();

  return (
    <section className="page-form">
      <div className="page-head">
        <h1>{m.devices.title}</h1>
      </div>
      <p className="muted">{m.devices.hint}</p>
      {created !== null ? (
        <NewToken
          created={created}
          onDone={() => {
            setCreated(null);
          }}
        />
      ) : fromBrowser ? (
        <AddDevice
          onCreated={(next) => {
            setCreated(next);
            void queryClient.invalidateQueries({ queryKey: DEVICES });
          }}
        />
      ) : (
        <Message tone="muted">{m.devices.addFromBrowser}</Message>
      )}
      <QueryView query={devices} loading={<DevicesLoading />}>
        {(list) => <DeviceList devices={list} />}
      </QueryView>
    </section>
  );
}
