import { type UseQueryResult, useQueryClient } from "@tanstack/react-query";
import { type ReactNode, useEffect } from "react";
import { useNavigate } from "react-router";
import { ApiError, isUnauthorized, Unreachable } from "../api/client";
import type { AuthState } from "../api/generated/AuthState";
import { AUTH_STATE, signedOut } from "../api/queries";
import { isDesktop, UNSET_TOKEN_COMMAND, useDesktopState } from "../desktop/api";
import { useI18n } from "../i18n";
import { Button, ButtonLink, ErrorState } from "../primitives";
import { paths } from "../paths";

interface Props<T> {
  query: UseQueryResult<T>;
  /** The skeleton of the view, shown while the data loads. */
  loading: ReactNode;
  /** Shown for a `404` instead of the error. */
  notFound?: ReactNode;
  children: (data: T) => ReactNode;
}

/** A refused call in a browser: the first account is missing, or the session ended. */
function SignedOut() {
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  useEffect(() => {
    if (queryClient.getQueryData<AuthState>(AUTH_STATE)?.state === "setup_required") {
      void navigate(paths.setup, { replace: true });
    } else {
      signedOut(queryClient, "ended");
    }
  }, [queryClient, navigate]);
  return null;
}

/** A refused call in the Windows app. Connecting again cannot help while `REPLAY_STUDIO_TOKEN` is set. */
function DesktopRefused() {
  const { m } = useI18n();
  const desktop = useDesktopState(true);
  return (
    <ErrorState
      title={m.auth.desktopTitle}
      action={
        <ButtonLink variant="primary" to={paths.settings}>
          {m.auth.desktopFix}
        </ButtonLink>
      }
    >
      <p>
        {desktop.data?.token === "environment"
          ? m.auth.desktopEnvironment(<code>{UNSET_TOKEN_COMMAND}</code>)
          : m.auth.desktopRefused}
      </p>
    </ErrorState>
  );
}

export function QueryView<T>({ query, loading, notFound, children }: Props<T>) {
  const { m } = useI18n();
  if (query.isPending) {
    return <>{loading}</>;
  }
  if (query.isError) {
    const error = query.error;
    if (isUnauthorized(error)) {
      return isDesktop() ? <DesktopRefused /> : <SignedOut />;
    }
    if (notFound !== undefined && error instanceof ApiError && error.status === 404) {
      return <>{notFound}</>;
    }
    const unreachable = error instanceof Unreachable;
    return (
      <ErrorState
        title={unreachable ? m.errors.unreachableTitle : m.common.errorTitle}
        action={
          <Button
            variant="primary"
            disabled={query.isFetching}
            onClick={() => void query.refetch()}
          >
            {query.isFetching ? m.common.retrying : m.common.retry}
          </Button>
        }
      >
        {unreachable ? (
          <p>{m.errors.unreachable}</p>
        ) : (
          <>
            <p>{m.errors.server}</p>
            <p>
              <code>{error.message}</code>
            </p>
          </>
        )}
      </ErrorState>
    );
  }
  return <>{children(query.data)}</>;
}
