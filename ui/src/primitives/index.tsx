import {
  type ComponentPropsWithRef,
  type CSSProperties,
  createElement,
  type HTMLAttributes,
  type InputHTMLAttributes,
  type ReactNode,
  useId,
} from "react";
import { Link, type LinkProps } from "react-router";
import { ALL_ACCENTS } from "../accents";
import type { Accent } from "../api/generated/Accent";
import type { Game } from "../api/generated/Game";
import type { Outcome } from "../api/generated/Outcome";
import type { Tone } from "../api/generated/Tone";
import type { Faction } from "../games";
import { useI18n } from "../i18n";

export { Tabs, type Tab } from "./Tabs";
export { ToastProvider, useToast } from "./Toast";
export { Tooltip, type TooltipAlign } from "./Tooltip";

function cx(...names: (string | false | null | undefined)[]): string {
  return names.filter(Boolean).join(" ");
}

/** Sets CSS custom properties, which React's style type does not know. */
export function cssVars(vars: Record<`--${string}`, string>): CSSProperties {
  return vars;
}

export type ButtonVariant = "primary" | "secondary" | "danger" | "ghost";
type Size = "sm" | "md";

function buttonClass(variant: ButtonVariant, size: Size, className?: string): string {
  return cx("btn", `btn-${variant}`, size === "sm" && "btn-sm", className);
}

export function Button({
  variant = "primary",
  size = "md",
  className,
  type = "button",
  ...rest
}: ComponentPropsWithRef<"button"> & { variant?: ButtonVariant; size?: Size }) {
  return <button type={type} className={buttonClass(variant, size, className)} {...rest} />;
}

/** A button with no look of its own: a whole card, a table header or a timeline span that acts. */
export function Pressable({
  className,
  type = "button",
  ...rest
}: ComponentPropsWithRef<"button">) {
  return <button type={type} className={cx("pressable", className)} {...rest} />;
}

export function ButtonLink({
  variant = "secondary",
  size = "md",
  className,
  ...rest
}: LinkProps & { variant?: ButtonVariant; size?: Size }) {
  return <Link className={buttonClass(variant, size, className)} {...rest} />;
}

type CardElement = "section" | "article" | "div" | "aside" | "header" | "form";
/** `tone` adds the coloured left stripe: only a status (good, info, warn, critical) has one. */
export function Card({
  as = "section",
  tone,
  className,
  ...rest
}: HTMLAttributes<HTMLElement> & { as?: CardElement; tone?: Tone }) {
  return createElement(as, {
    className: cx("card", tone !== undefined && `card-tone tone-${tone}`, className),
    ...rest,
  });
}

export type BadgeProps =
  | { kind: "result"; game: Game; outcome: Outcome; large?: boolean }
  | { kind: "tier"; tone: Tone }
  | { kind: "revoked" }
  | { kind: "status"; tone: Tone; label: string }
  | { kind: "faction"; faction: Faction; you?: boolean; ai?: boolean };

export function FactionIcon({ faction, size = "md" }: { faction: Faction; size?: Size | "lg" }) {
  return (
    <svg
      className={cx("faction-icon", `faction-icon-${size}`)}
      style={cssVars({ "--faction": faction.color })}
      viewBox="0 0 24 24"
      aria-hidden="true"
    >
      <path d={faction.icon} fillRule="evenodd" />
    </svg>
  );
}

export function Badge(props: BadgeProps) {
  const { m } = useI18n();
  switch (props.kind) {
    case "result":
      return (
        <span
          className={cx(
            "badge",
            `badge-result result-${props.outcome}`,
            props.large === true && "badge-lg",
          )}
        >
          {m.outcome[props.game][props.outcome]}
        </span>
      );
    case "tier":
      return <span className={`badge badge-tier tone-${props.tone}`}>{m.tone[props.tone]}</span>;
    case "revoked":
      return <span className="badge badge-tier badge-muted">{m.devices.revokedBadge}</span>;
    case "status":
      return <span className={`badge badge-tier tone-${props.tone}`}>{props.label}</span>;
    case "faction":
      return (
        <span
          className={cx("badge badge-faction", props.you === true && "is-you")}
          style={cssVars({ "--faction": props.faction.color })}
        >
          <FactionIcon faction={props.faction} size="sm" />
          <span>{props.faction.name}</span>
          {props.you === true && <small className="badge-tag">{m.common.you}</small>}
          {props.ai === true && <small className="badge-tag">{m.common.ai}</small>}
        </span>
      );
  }
}

interface FieldProps {
  label: ReactNode;
  hint?: ReactNode | undefined;
  hideLabel?: boolean | undefined;
}

function Field({
  id,
  label,
  hint,
  hideLabel,
  hintId,
  children,
}: FieldProps & { id: string; hintId: string; children: ReactNode }) {
  return (
    <div className="field">
      <label htmlFor={id} className={hideLabel === true ? "sr-only" : "field-label"}>
        {label}
      </label>
      {children}
      {hint !== undefined && (
        <p id={hintId} className="field-hint">
          {hint}
        </p>
      )}
    </div>
  );
}

export function Input({
  label,
  hint,
  hideLabel,
  action,
  className,
  ...input
}: InputHTMLAttributes<HTMLInputElement> & FieldProps & { action?: ReactNode }) {
  const id = useId();
  const hintId = `${id}-hint`;
  return (
    <Field id={id} hintId={hintId} label={label} hint={hint} hideLabel={hideLabel}>
      <div className="field-row">
        <input
          id={id}
          className={cx("input", className)}
          aria-describedby={hint === undefined ? undefined : hintId}
          {...input}
        />
        {action}
      </div>
    </Field>
  );
}

export function Select<V extends string>({
  label,
  hint,
  hideLabel,
  value,
  options,
  onChange,
  size = "md",
}: FieldProps & {
  value: V;
  options: readonly { value: V; label: string }[];
  onChange: (value: V) => void;
  size?: Size;
}) {
  const id = useId();
  const hintId = `${id}-hint`;
  return (
    <Field id={id} hintId={hintId} label={label} hint={hint} hideLabel={hideLabel}>
      <select
        id={id}
        className={cx("select", size === "sm" && "select-sm")}
        value={value}
        aria-describedby={hint === undefined ? undefined : hintId}
        onChange={(event) => {
          const picked = options.find((o) => o.value === event.target.value);
          if (picked) {
            onChange(picked.value);
          }
        }}
      >
        {options.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
    </Field>
  );
}

export function Toggle({
  label,
  description,
  checked,
  onChange,
}: {
  label: ReactNode;
  description?: ReactNode;
  checked: boolean;
  onChange: (checked: boolean) => void;
}) {
  return (
    <label className="toggle">
      <input
        type="checkbox"
        role="switch"
        className="toggle-input"
        checked={checked}
        onChange={(event) => {
          onChange(event.target.checked);
        }}
      />
      <span className="toggle-track" aria-hidden="true" />
      <span className="toggle-text">
        <span className="toggle-label">{label}</span>
        {description !== undefined && <span className="toggle-description">{description}</span>}
      </span>
    </label>
  );
}

/** One option shown as a card: a radio among others, or a checkbox when several may be chosen. */
export function Choice({
  name,
  type = "radio",
  title,
  description,
  checked,
  onSelect,
}: {
  name: string;
  type?: "radio" | "checkbox";
  title: ReactNode;
  description: ReactNode;
  checked: boolean;
  onSelect: () => void;
}) {
  return (
    <label className="choice">
      <input type={type} name={name} checked={checked} onChange={onSelect} />
      <span className="choice-text">
        <strong>{title}</strong>
        <span className="choice-description">{description}</span>
      </span>
    </label>
  );
}

/**
 * One game's accent, chosen from `ALL_ACCENTS`: a radio group of colour swatches. Each swatch is a 44 px
 * target that wears its own palette, and says its name to a screen reader through `label`.
 */
export function AccentSwatches({
  legend,
  name,
  value,
  label,
  disabled = false,
  onSelect,
}: {
  legend: ReactNode;
  name: string;
  value: Accent;
  label: (accent: Accent) => string;
  disabled?: boolean;
  onSelect: (accent: Accent) => void;
}) {
  return (
    <fieldset className="swatches" disabled={disabled}>
      <legend>{legend}</legend>
      <div className="swatch-row">
        {ALL_ACCENTS.map((accent) => (
          <label key={accent} className="swatch" data-accent={accent} title={label(accent)}>
            <input
              type="radio"
              className="sr-only"
              name={name}
              checked={value === accent}
              onChange={() => {
                onSelect(accent);
              }}
            />
            <span className="swatch-chip" aria-hidden="true" />
            <span className="sr-only">{label(accent)}</span>
          </label>
        ))}
      </div>
    </fieldset>
  );
}

export type SkeletonShape = "line" | "title" | "row" | "block" | "video" | "badge";

export function Skeleton({ shape = "line", width }: { shape?: SkeletonShape; width?: number }) {
  return (
    <span
      className={`skeleton skeleton-${shape}`}
      style={width === undefined ? undefined : { width: `${String(width)}%` }}
      aria-hidden="true"
    />
  );
}

/** Wraps the skeletons of a view that is loading. */
export function Loading({ children, className }: { children: ReactNode; className?: string }) {
  const { m } = useI18n();
  return (
    <div
      className={cx("loading", className)}
      role="status"
      aria-busy="true"
      aria-label={m.common.loading}
    >
      {children}
    </div>
  );
}

export type IconName = "film" | "list" | "alert" | "compass" | "check";

const ICONS: Record<IconName, string> = {
  film: "M3 5 H21 V19 H3 Z M5 7 V9 H7 V7 Z M5 11 V13 H7 V11 Z M5 15 V17 H7 V15 Z M17 7 V9 H19 V7 Z M17 11 V13 H19 V11 Z M17 15 V17 H19 V15 Z M10 9 V15 L15 12 Z",
  list: "M3 5 H21 V8 H3 Z M3 10.5 H21 V13.5 H3 Z M3 16 H21 V19 H3 Z",
  alert: "M12 2 L23 21 H1 Z M11 9 V14.5 H13 V9 Z M11 16.5 V18.5 H13 V16.5 Z",
  compass:
    "M12 2 A10 10 0 1 1 12 22 A10 10 0 1 1 12 2 Z M12 4.5 A7.5 7.5 0 1 0 12 19.5 A7.5 7.5 0 1 0 12 4.5 Z M16 8 L13.5 13.5 L8 16 L10.5 10.5 Z",
  check: "M4 12.5 L6 10.5 L10 14.5 L18 6.5 L20 8.5 L10 18.5 Z",
};

export function Icon({ name, className }: { name: IconName; className?: string }) {
  return (
    <svg className={cx("icon", className)} viewBox="0 0 24 24" aria-hidden="true">
      <path d={ICONS[name]} fillRule="evenodd" />
    </svg>
  );
}

const HEADINGS = { 1: "h1", 2: "h2", 3: "h3" } as const;

export function EmptyState({
  icon = "list",
  title,
  children,
  action,
  headingLevel = 2,
}: {
  icon?: IconName;
  title: ReactNode;
  children?: ReactNode;
  action?: ReactNode;
  headingLevel?: 1 | 2 | 3;
}) {
  const Heading = HEADINGS[headingLevel];
  return (
    <Card as="div" className="state">
      <Icon name={icon} className="state-icon" />
      <Heading className="state-title">{title}</Heading>
      {children !== undefined && <div className="state-body">{children}</div>}
      {action !== undefined && <div className="state-action">{action}</div>}
    </Card>
  );
}

export function ErrorState({
  title,
  children,
  action,
}: {
  title?: ReactNode;
  children: ReactNode;
  action?: ReactNode;
}) {
  const { m } = useI18n();
  return (
    <Card as="div" tone="critical" className="state state-error" role="alert">
      <Icon name="alert" className="state-icon" />
      <h2 className="state-title">{title ?? m.common.errorTitle}</h2>
      <div className="state-body">{children}</div>
      {action !== undefined && <div className="state-action">{action}</div>}
    </Card>
  );
}

/** Secondary detail the reader opens on demand: advanced options, help, developer notes. */
export function Disclosure({
  summary,
  children,
  className,
}: {
  summary: ReactNode;
  children: ReactNode;
  className?: string;
}) {
  return (
    <details className={cx("disclosure", className)}>
      <summary>{summary}</summary>
      <div className="disclosure-body">{children}</div>
    </details>
  );
}

export type MessageTone = "good" | "critical" | "warn" | "info" | "muted";

/** A one-line outcome under a form or a step. */
export function Message({
  tone,
  role,
  children,
}: {
  tone: MessageTone;
  role?: "status" | "alert";
  children: ReactNode;
}) {
  return (
    <p className={`message tone-${tone}`} role={role}>
      {children}
    </p>
  );
}

export function Stat({
  label,
  value,
  sub,
}: {
  label: ReactNode;
  value: ReactNode;
  sub?: ReactNode;
}) {
  return (
    <div className="stat">
      <dt className="stat-label">{label}</dt>
      <dd className="stat-value">{value}</dd>
      {sub !== undefined && <dd className="stat-sub">{sub}</dd>}
    </div>
  );
}

/** Timers, durations, dates and counts: a monospace face with tabular figures. */
export function Num({ children, className }: { children: ReactNode; className?: string }) {
  return <span className={cx("num", className)}>{children}</span>;
}
