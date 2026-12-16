import type { UseQueryResult } from "@tanstack/react-query";
import type { ReactNode } from "react";
import { Link } from "react-router";
import { isUnauthorized } from "../api/client";
import { isDesktop } from "../desktop/api";
import { TokenPrompt } from "./TokenPrompt";

interface Props<T> {
  query: UseQueryResult<T>;
  children: (data: T) => ReactNode;
}

export function QueryView<T>({ query, children }: Props<T>) {
  if (query.isPending) {
    return <p className="muted">Loading</p>;
  }
  if (query.isError) {
    if (isUnauthorized(query.error)) {
      return isDesktop() ? (
        <p role="alert" className="panel error">
          The server refused the token. <Link to="/settings">Change it in the settings.</Link>
        </p>
      ) : (
        <TokenPrompt />
      );
    }
    return (
      <p role="alert" className="error">
        {query.error.message}
      </p>
    );
  }
  return <>{children(query.data)}</>;
}
