import { cloneElement, type ReactElement, type ReactNode, useId } from "react";

/**
 * Shows `content` while the pointer is over `children` or focus is inside it.
 * The child is described by the tooltip, so a screen reader reads it too.
 */
export function Tooltip({
  content,
  children,
  placement = "top",
}: {
  content: ReactNode;
  children: ReactElement<{ "aria-describedby"?: string }>;
  placement?: "top" | "bottom";
}) {
  const id = useId();
  return (
    <span className={`tooltip-host tooltip-${placement}`}>
      {cloneElement(children, { "aria-describedby": id })}
      <span role="tooltip" id={id} className="tooltip">
        {content}
      </span>
    </span>
  );
}
