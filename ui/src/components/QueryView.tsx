import type { UseQueryResult } from "@tanstack/react-query";
import type { ReactNode } from "react";
import { Link } from "react-router";
import { isUnauthorized } from "../api/client";
import { isDesktop } from "../desktop/api";
import { useI18n } from "../i18n";
import { Button, ErrorState } from "../primitives";
import { TokenPrompt } from "./TokenPrompt";

interface Props<T> {
  query: UseQueryResult<T>;
  /** The skeleton of the view, shown while the data loads. */
  loading: ReactNode;
  children: (data: T) => ReactNode;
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
        <TokenPrompt />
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
