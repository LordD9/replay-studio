import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useId, useRef, useState } from "react";
import { Link, useNavigate } from "react-router";
import { logOut } from "../api/client";
import type { Account } from "../api/generated/Account";
import { signedOut } from "../api/queries";
import { LanguageSelect } from "../components/LanguageSelect";
import { useI18n } from "../i18n";
import { Button, useToast } from "../primitives";
import { failureText } from "./failure";
import { paths } from "../paths";

/**
 * A disclosure, not an ARIA menu: Tab walks through it, Escape or a click outside closes it.
 * The Windows app has no session to end, so it has no "Log out".
 */
export function AccountMenu({ account, canLogOut }: { account: Account; canLogOut: boolean }) {
  const { m, locale } = useI18n();
  const toast = useToast();
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  const [open, setOpen] = useState(false);
  const root = useRef<HTMLDivElement>(null);
  const toggle = useRef<HTMLButtonElement>(null);
  const panel = useId();

  const close = () => {
    setOpen(false);
  };

  useEffect(() => {
    if (!open) {
      return;
    }
    const outside = (event: MouseEvent) => {
      if (!(event.target instanceof Node && root.current?.contains(event.target))) {
        setOpen(false);
      }
    };
    const escape = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setOpen(false);
        toggle.current?.focus();
      }
    };
    document.addEventListener("mousedown", outside);
    document.addEventListener("keydown", escape);
    return () => {
      document.removeEventListener("mousedown", outside);
      document.removeEventListener("keydown", escape);
    };
  }, [open]);

  async function leave() {
    try {
      await logOut();
      signedOut(queryClient, "chosen");
      await navigate(paths.login, { replace: true });
    } catch (failure) {
      toast(failureText(failure, m, locale), "critical");
    }
  }

  return (
    <div
      className="account"
      ref={root}
      onBlur={(event) => {
        if (!(event.relatedTarget instanceof Node && root.current?.contains(event.relatedTarget))) {
          setOpen(false);
        }
      }}
    >
      <Button
        ref={toggle}
        variant="ghost"
        size="sm"
        className="account-toggle"
        aria-expanded={open}
        aria-controls={panel}
        onClick={() => {
          setOpen(!open);
        }}
      >
        <span className="account-avatar" aria-hidden="true">
          {account.username.charAt(0).toUpperCase()}
        </span>
        <span className="account-name sr-only-phone">{account.username}</span>{" "}
        <span className="sr-only">{m.account.menu}</span>
      </Button>
      {open && (
        <div id={panel} className="account-panel">
          <p className="account-who">
            <span>{m.account.signedInAs}</span>
            <strong>{account.username}</strong>
          </p>
          <Link className="account-item" to={paths.password} onClick={close}>
            {m.account.password}
          </Link>
          <Link className="account-item" to={paths.devices} onClick={close}>
            {m.account.devices}
          </Link>
          <Link className="account-item" to={paths.games} onClick={close}>
            {m.account.games}
          </Link>
          <LanguageSelect place="menu" />
          {canLogOut && (
            <Button variant="secondary" size="sm" onClick={() => void leave()}>
              {m.account.logOut}
            </Button>
          )}
        </div>
      )}
    </div>
  );
}
