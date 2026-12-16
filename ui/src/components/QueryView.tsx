import type { UseQueryResult } from "@tanstack/react-query";
import type { ReactNode } from "react";
import { isUnauthorized } from "../api/client";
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
      return <TokenPrompt />;
    }
    return (
      <p role="alert" className="error">
        {query.error.message}
      </p>
    );
  }
  return <>{children(query.data)}</>;
}
