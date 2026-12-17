import { type UseQueryResult, useQueryClient } from "@tanstack/react-query";
import { type ReactNode, useEffect } from "react";
import { Link, useNavigate } from "react-router";
import { isUnauthorized } from "../api/client";
import type { AuthState } from "../api/generated/AuthState";
import { AUTH_STATE, signedOut } from "../api/queries";
import { isDesktop } from "../desktop/api";
import { useI18n } from "../i18n";
import { Button, ErrorState } from "../primitives";

interface Props<T> {
  query: UseQueryResult<T>;
  /** The skeleton of the view, shown while the data loads. */
  loading: ReactNode;
  children: (data: T) => ReactNode;
}

/** A refused call in a browser: the first account is missing, or the session ended. */
function SignedOut() {
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  useEffect(() => {
    if (queryClient.getQueryData<AuthState>(AUTH_STATE)?.state === "setup_required") {
      void navigate("/setup", { replace: true });
    } else {
      signedOut(queryClient);
    }
  }, [queryClient, navigate]);
  return null;
}

export function QueryView<T>({ query, loading, children }: Props<T>) {
  const { m } = useI18n();
  if (query.isPending) {
    return <>{loading}</>;
  }
  if (query.isError) {
    if (isUnauthorized(query.error)) {
      return isDesktop() ? (
        <ErrorState title={m.auth.desktopTitle}>
          <p>
            {m.auth.desktopRefused} <Link to="/settings">{m.auth.desktopFix}</Link>
          </p>
        </ErrorState>
      ) : (
        <SignedOut />
      );
    }
    return (
      <ErrorState
        action={
          <Button variant="secondary" onClick={() => void query.refetch()}>
            {m.common.retry}
          </Button>
        }
      >
        <p>{query.error.message}</p>
      </ErrorState>
    );
  }
  return <>{children(query.data)}</>;
}
