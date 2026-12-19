import { useQueryClient } from "@tanstack/react-query";
import { type KeyboardEvent, type PointerEvent, useEffect, useRef, useState } from "react";
import { type MinimapChange, saveMinimap } from "../api/client";
import type { MinimapBox } from "../api/generated/MinimapBox";
import type { MinimapColours } from "../api/generated/MinimapColours";
import { PREFERENCES } from "../api/queries";
import { failureText } from "../auth/failure";
import { useI18n } from "../i18n";
import type { Box } from "../media";
import { KEY_STEP, moveBox, parseHexColour, resizeBox, savable } from "../minimap";
import { Button, Input, Message, useToast } from "../primitives";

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

/** One row per colour the game fixes: yours, two allies' and three enemies'. */
const SLOTS = ["you", "ally1", "ally2", "enemy1", "enemy2", "enemy3"] as const;
type Slot = (typeof SLOTS)[number];
type Typed = Record<Slot, string>;

const NOT_SET: Typed = { you: "", ally1: "", ally2: "", enemy1: "", enemy2: "", enemy3: "" };

function typedFrom(colours: MinimapColours | null): Typed {
  if (colours === null) {
    return NOT_SET;
  }
  const [ally1, ally2] = colours.allies;
  const [enemy1, enemy2, enemy3] = colours.enemies;
  return { you: colours.you, ally1, ally2, enemy1, enemy2, enemy3 };
}

/** The six colours, all of them or none. `null` while a code is invalid or only some are filled in. */
function colourChoice(typed: Typed): { colours: MinimapColours | null } | null {
  if (SLOTS.every((slot) => typed[slot].trim() === "")) {
    return { colours: null };
  }
  const you = parseHexColour(typed.you);
  const ally1 = parseHexColour(typed.ally1);
  const ally2 = parseHexColour(typed.ally2);
  const enemy1 = parseHexColour(typed.enemy1);
  const enemy2 = parseHexColour(typed.enemy2);
  const enemy3 = parseHexColour(typed.enemy3);
  return you === null ||
    ally1 === null ||
    ally2 === null ||
    enemy1 === null ||
    enemy2 === null ||
    enemy3 === null
    ? null
    : { colours: { you, allies: [ally1, ally2], enemies: [enemy1, enemy2, enemy3] } };
}

function ColourField({
  slot,
  text,
  all,
  onChange,
}: {
  slot: Slot;
  text: string;
  all: Typed;
  onChange: (text: string) => void;
}) {
  const { m } = useI18n();
  const label = m.minimap.colours[slot];
  const parsed = parseHexColour(text);
  const empty = text.trim() === "";
  const someFilled = SLOTS.some((other) => all[other].trim() !== "");
  const problem = empty
    ? someFilled
      ? m.minimap.colours.missing
      : undefined
    : parsed === null
      ? m.minimap.colours.invalid
      : undefined;
  return (
    <div className="minimap-colour">
      <Input
        label={label}
        value={text}
        placeholder={m.minimap.colours.placeholder}
        spellCheck={false}
        autoComplete="off"
        aria-invalid={problem !== undefined}
        hint={problem}
        onChange={(event) => {
          onChange(event.target.value);
        }}
      />
      <Input
        type="color"
        label={m.minimap.colours.swatch(label)}
        hideLabel
        className="minimap-swatch"
        value={parsed ?? ""}
        onChange={(event) => {
          onChange(event.target.value);
        }}
      />
    </div>
  );
}

/**
 * What the player may do with the box and the team colours: keep them, go back to the default crop,
 * clear the colours, or leave it.
 */
export function MinimapPanel({
  box,
  colours,
  onClose,
}: {
  box: MinimapBox;
  colours: MinimapColours | null;
  onClose: () => void;
}) {
  const { m, locale } = useI18n();
  const toast = useToast();
  const queryClient = useQueryClient();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [typed, setTyped] = useState<Typed>(typedFrom(colours));
  const choice = colourChoice(typed);

  async function store(change: MinimapChange, done: string) {
    setBusy(true);
    setError(null);
    try {
      queryClient.setQueryData(PREFERENCES, await saveMinimap(change));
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
      <fieldset className="minimap-colours">
        <legend>{m.minimap.colours.legend}</legend>
        <p>{m.minimap.colours.help}</p>
        <div className="minimap-colour-inputs">
          {SLOTS.map((slot) => (
            <ColourField
              key={slot}
              slot={slot}
              text={typed[slot]}
              all={typed}
              onChange={(text) => {
                setTyped((before) => ({ ...before, [slot]: text }));
              }}
            />
          ))}
        </div>
      </fieldset>
      <div className="minimap-actions">
        <Button
          size="sm"
          disabled={busy || choice === null}
          onClick={() => {
            if (choice !== null) {
              void store(
                { minimap: savable(box), minimap_colours: choice.colours },
                m.minimap.saved,
              );
            }
          }}
        >
          {m.minimap.save}
        </Button>
        <Button
          variant="secondary"
          size="sm"
          disabled={busy}
          onClick={() => void store({ minimap: null }, m.minimap.resetDone)}
        >
          {m.minimap.reset}
        </Button>
        <Button
          variant="secondary"
          size="sm"
          disabled={busy || colours === null}
          onClick={() => void store({ minimap_colours: null }, m.minimap.colours.cleared)}
        >
          {m.minimap.colours.clear}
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
