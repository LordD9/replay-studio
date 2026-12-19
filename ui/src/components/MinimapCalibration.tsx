import { useQueryClient } from "@tanstack/react-query";
import { type KeyboardEvent, type PointerEvent, useEffect, useRef, useState } from "react";
import { saveMinimap } from "../api/client";
import type { MinimapBox } from "../api/generated/MinimapBox";
import { PREFERENCES } from "../api/queries";
import { failureText } from "../auth/failure";
import { useI18n } from "../i18n";
import type { Box } from "../media";
import { KEY_STEP, moveBox, resizeBox, savable } from "../minimap";
import { Button, Message, useToast } from "../primitives";

const ARROWS: Partial<Record<string, readonly [number, number]>> = {
  ArrowLeft: [-KEY_STEP, 0],
  ArrowRight: [KEY_STEP, 0],
  ArrowUp: [0, -KEY_STEP],
  ArrowDown: [0, KEY_STEP],
};

interface Drag {
  kind: "move" | "resize";
  /** Pointer position when the drag started, in client pixels. */
  x: number;
  y: number;
  origin: MinimapBox;
}

/**
 * The box over the frame the video displays, in percent of the frame. Drag it to move it, drag the
 * corner to resize it, or use the arrow keys, with Shift to resize.
 */
export function MinimapOverlay({
  frame,
  box,
  onChange,
}: {
  frame: Box;
  box: MinimapBox;
  onChange: (box: MinimapBox) => void;
}) {
  const { m } = useI18n();
  const frameRef = useRef<HTMLDivElement>(null);
  const boxRef = useRef<HTMLDivElement>(null);
  const [drag, setDrag] = useState<Drag | null>(null);

  useEffect(() => {
    if (drag === null) {
      return;
    }
    const onMove = (event: globalThis.PointerEvent) => {
      const bounds = frameRef.current?.getBoundingClientRect();
      if (bounds === undefined || bounds.width <= 0 || bounds.height <= 0) {
        return;
      }
      const dx = ((event.clientX - drag.x) / bounds.width) * 100;
      const dy = ((event.clientY - drag.y) / bounds.height) * 100;
      onChange(
        drag.kind === "move" ? moveBox(drag.origin, dx, dy) : resizeBox(drag.origin, dx, dy),
      );
    };
    const end = () => {
      setDrag(null);
    };
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", end);
    window.addEventListener("pointercancel", end);
    return () => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", end);
      window.removeEventListener("pointercancel", end);
    };
  }, [drag, onChange]);

  const start = (kind: Drag["kind"]) => (event: PointerEvent) => {
    event.preventDefault();
    event.stopPropagation();
    boxRef.current?.focus();
    setDrag({ kind, x: event.clientX, y: event.clientY, origin: box });
  };

  const onKeyDown = (event: KeyboardEvent) => {
    const step = ARROWS[event.key];
    if (step === undefined) {
      return;
    }
    const [dx, dy] = step;
    onChange(event.shiftKey ? resizeBox(box, dx, dy) : moveBox(box, dx, dy));
    // The player seeks on the arrow keys.
    event.preventDefault();
    event.stopPropagation();
  };

  return (
    <div
      ref={frameRef}
      className="minimap-frame"
      style={{
        left: `${String(frame.left)}%`,
        top: `${String(frame.top)}%`,
        width: `${String(frame.width)}%`,
        height: `${String(frame.height)}%`,
      }}
    >
      <div
        ref={boxRef}
        className="minimap-box"
        role="group"
        tabIndex={0}
        aria-label={m.minimap.box}
        onPointerDown={start("move")}
        onKeyDown={onKeyDown}
        style={{
          left: `${String(box.left)}%`,
          top: `${String(box.top)}%`,
          width: `${String(box.width)}%`,
          height: `${String(box.height)}%`,
        }}
      >
        <div
          className="minimap-handle"
          role="presentation"
          title={m.minimap.handle}
          onPointerDown={start("resize")}
        />
      </div>
    </div>
  );
}

/** What the player may do with the box: keep it, go back to the default crop, or leave it. */
export function MinimapPanel({ box, onClose }: { box: MinimapBox; onClose: () => void }) {
  const { m, locale } = useI18n();
  const toast = useToast();
  const queryClient = useQueryClient();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function store(minimap: MinimapBox | null, done: string) {
    setBusy(true);
    setError(null);
    try {
      queryClient.setQueryData(PREFERENCES, await saveMinimap(minimap));
      toast(done);
      onClose();
    } catch (failure) {
      setError(failureText(failure, m, locale, {}));
      setBusy(false);
    }
  }

  return (
    <section className="minimap-panel" aria-label={m.minimap.region}>
      <p>{m.minimap.help}</p>
      <div className="minimap-actions">
        <Button size="sm" disabled={busy} onClick={() => void store(savable(box), m.minimap.saved)}>
          {m.minimap.save}
        </Button>
        <Button
          variant="secondary"
          size="sm"
          disabled={busy}
          onClick={() => void store(null, m.minimap.resetDone)}
        >
          {m.minimap.reset}
        </Button>
        <Button variant="ghost" size="sm" disabled={busy} onClick={onClose}>
          {m.minimap.cancel}
        </Button>
      </div>
      {error !== null && (
        <Message tone="critical" role="alert">
          {error}
        </Message>
      )}
    </section>
  );
}
