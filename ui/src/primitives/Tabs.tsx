import { type KeyboardEvent, type ReactNode, useId, useRef, useState } from "react";

export interface Tab<K extends string> {
  id: K;
  label: ReactNode;
  /** Shown after the label, like a count. */
  extra?: ReactNode;
  panel: ReactNode;
}

/** WAI-ARIA tabs: arrows, Home and End move between tabs, only the open panel is rendered. */
export function Tabs<K extends string>({
  label,
  tabs,
  initial,
}: {
  label: string;
  tabs: readonly Tab<K>[];
  initial?: K;
}) {
  const id = useId();
  const [selected, setSelected] = useState<K | undefined>(initial ?? tabs[0]?.id);
  const buttons = useRef(new Map<K, HTMLButtonElement>());
  const open = tabs.find((t) => t.id === selected) ?? tabs[0];

  const move = (event: KeyboardEvent<HTMLButtonElement>, index: number) => {
    const last = tabs.length - 1;
    const target =
      event.key === "ArrowRight"
        ? index === last
          ? 0
          : index + 1
        : event.key === "ArrowLeft"
          ? index === 0
            ? last
            : index - 1
          : event.key === "Home"
            ? 0
            : event.key === "End"
              ? last
              : undefined;
    const tab = target === undefined ? undefined : tabs[target];
    if (tab) {
      event.preventDefault();
      setSelected(tab.id);
      buttons.current.get(tab.id)?.focus();
    }
  };

  return (
    <div className="tabs">
      <div className="tab-list" role="tablist" aria-label={label}>
        {tabs.map((tab, index) => {
          const active = tab.id === open?.id;
          return (
            <button
              key={tab.id}
              ref={(button) => {
                if (button) {
                  buttons.current.set(tab.id, button);
                } else {
                  buttons.current.delete(tab.id);
                }
              }}
              type="button"
              role="tab"
              id={`${id}-${tab.id}-tab`}
              className="tab"
              aria-selected={active}
              aria-controls={`${id}-${tab.id}-panel`}
              tabIndex={active ? 0 : -1}
              onClick={() => {
                setSelected(tab.id);
              }}
              onKeyDown={(event) => {
                move(event, index);
              }}
            >
              {tab.label}
              {tab.extra !== undefined && (
                <>
                  {" "}
                  <span className="tab-extra">{tab.extra}</span>
                </>
              )}
            </button>
          );
        })}
      </div>
      {open && (
        <div
          className="tab-panel"
          role="tabpanel"
          id={`${id}-${open.id}-panel`}
          aria-labelledby={`${id}-${open.id}-tab`}
        >
          {open.panel}
        </div>
      )}
    </div>
  );
}
