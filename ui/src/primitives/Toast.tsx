import { createContext, type ReactNode, useCallback, useContext, useRef, useState } from "react";
import { useI18n } from "../i18n";

export type ToastTone = "good" | "critical" | "info";

interface Toast {
  id: number;
  tone: ToastTone;
  text: string;
}

const SHOWN_MS = 4000;

type Show = (text: string, tone?: ToastTone) => void;

const Context = createContext<Show>(() => undefined);

export function useToast(): Show {
  return useContext(Context);
}

/** Short confirmations in a corner. Each is announced, then leaves on its own. */
export function ToastProvider({ children }: { children: ReactNode }) {
  const { m } = useI18n();
  const [toasts, setToasts] = useState<Toast[]>([]);
  const next = useRef(0);

  const dismiss = useCallback((id: number) => {
    setToasts((current) => current.filter((t) => t.id !== id));
  }, []);

  const show = useCallback<Show>(
    (text, tone = "good") => {
      next.current += 1;
      const id = next.current;
      setToasts((current) => [...current, { id, tone, text }]);
      window.setTimeout(() => {
        dismiss(id);
      }, SHOWN_MS);
    },
    [dismiss],
  );

  return (
    <Context value={show}>
      {children}
      <section className="toasts" aria-label={m.common.notifications}>
        {toasts.map((toast) => (
          <div key={toast.id} className={`toast tone-${toast.tone}`} role="status">
            <span>{toast.text}</span>
            <button
              type="button"
              className="btn btn-ghost btn-sm toast-close"
              aria-label={m.common.dismiss}
              onClick={() => {
                dismiss(toast.id);
              }}
            >
              ×
            </button>
          </div>
        ))}
      </section>
    </Context>
  );
}
