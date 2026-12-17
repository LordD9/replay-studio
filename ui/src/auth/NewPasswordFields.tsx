import { useI18n } from "../i18n";
import { Input } from "../primitives";
import { PASSWORD_MAX, passwordStrength } from "./rules";

/** A new password typed twice, with a strength hint read out as it changes. */
export function NewPasswordFields({
  password,
  confirm,
  onPassword,
  onConfirm,
  label,
  confirmLabel,
}: {
  password: string;
  confirm: string;
  onPassword: (value: string) => void;
  onConfirm: (value: string) => void;
  label: string;
  confirmLabel: string;
}) {
  const { m } = useI18n();
  const strength = passwordStrength(password);
  return (
    <>
      <Input
        label={label}
        type="password"
        autoComplete="new-password"
        maxLength={PASSWORD_MAX}
        value={password}
        onChange={(event) => {
          onPassword(event.target.value);
        }}
        hint={
          <span className="strength" data-strength={strength} aria-live="polite">
            <span className="meter" aria-hidden="true">
              <span className="meter-fill" />
            </span>
            <span>{m.auth.strength[strength]}</span>
          </span>
        }
      />
      <Input
        label={confirmLabel}
        type="password"
        autoComplete="new-password"
        maxLength={PASSWORD_MAX}
        value={confirm}
        onChange={(event) => {
          onConfirm(event.target.value);
        }}
      />
    </>
  );
}
