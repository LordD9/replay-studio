import { cloneElement, type ReactElement, type ReactNode, useId, useRef } from "react";

/** The gap a tooltip keeps from the edge of the screen. */
const EDGE_GAP = 8;

/** Moves a shown tooltip back inside the screen by what sticks out, so a child near an edge keeps it readable. */
function keepOnScreen(tip: HTMLElement | null) {
  if (tip === null) {
    return;
  }
  tip.style.removeProperty("--tooltip-nudge");
  const { left, right, width } = tip.getBoundingClientRect();
  if (width === 0) {
    return;
  }
  const screen = document.documentElement.clientWidth;
  const nudge = Math.max(EDGE_GAP - left, Math.min(0, screen - EDGE_GAP - right));
  if (nudge !== 0) {
    tip.style.setProperty("--tooltip-nudge", `${String(nudge)}px`);
  }
}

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
  const tip = useRef<HTMLSpanElement>(null);
  // The pointer event can come before the browser shows the tooltip for :hover, so it is measured a frame later.
  const show = () => {
    requestAnimationFrame(() => {
      keepOnScreen(tip.current);
    });
  };
  return (
    <span className={`tooltip-host tooltip-${placement}`} onPointerEnter={show} onFocus={show}>
      {cloneElement(children, { "aria-describedby": id })}
      <span ref={tip} role="tooltip" id={id} className="tooltip">
        {content}
      </span>
    </span>
  );
}
