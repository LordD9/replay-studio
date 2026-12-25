import { cloneElement, type ReactElement, type ReactNode, useId } from "react";

export type TooltipAlign = "start" | "center" | "end";

/**
 * Shows `content` while the pointer is over `children` or focus is inside it.
 * The child is described by the tooltip, so a screen reader reads it too.
 */
export function Tooltip({
  content,
  children,
  placement = "top",
  align = "center",
}: {
  content: ReactNode;
  children: ReactElement<{ "aria-describedby"?: string }>;
  placement?: "top" | "bottom";
  /** Which edge of the child the tooltip lines up with. A child near an edge of the screen aligns with that edge. */
  align?: TooltipAlign;
}) {
  const id = useId();
  return (
    <span className={`tooltip-host tooltip-${placement} tooltip-align-${align}`}>
      {cloneElement(children, { "aria-describedby": id })}
      <span role="tooltip" id={id} className="tooltip">
        {content}
      </span>
    </span>
  );
}
