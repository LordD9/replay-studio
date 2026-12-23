import { createContext, type ReactNode, useContext, useEffect, useState } from "react";
import type { Game } from "../api/generated/Game";
import { type Item, itemOf } from "../games";
import { en, type Messages } from "./en";
import { fr } from "./fr";

export type Locale = "en" | "fr";

export const LOCALES: Record<Locale, { name: string; messages: Messages }> = {
  en: { name: "English", messages: en },
  fr: { name: "Français", messages: fr },
};

const KEY = "replay-studio-locale";

function isLocale(value: string | null): value is Locale {
  return value !== null && Object.hasOwn(LOCALES, value);
}

/** The remembered choice, else the first browser or OS language we speak, else English. */
export function initialLocale(): Locale {
  const saved = localStorage.getItem(KEY);
  if (isLocale(saved)) {
    return saved;
  }
  const spoken = navigator.languages.map((tag) => tag.slice(0, 2).toLowerCase()).find(isLocale);
  return spoken ?? "en";
}

interface I18n {
  locale: Locale;
  m: Messages;
  setLocale: (locale: Locale) => void;
}

const Context = createContext<I18n>({ locale: "en", m: en, setLocale: () => undefined });

export function LocaleProvider({ children }: { children: ReactNode }) {
  const [locale, setLocale] = useState(initialLocale);
  useEffect(() => {
    document.documentElement.lang = locale;
  }, [locale]);
  const choose = (next: Locale) => {
    localStorage.setItem(KEY, next);
    setLocale(next);
  };
  return (
    <Context value={{ locale, m: LOCALES[locale].messages, setLocale: choose }}>{children}</Context>
  );
}

export function useI18n(): I18n {
  return useContext(Context);
}

/** What `game` calls one match, in the language shown. */
export function useItem(game: Game): Item {
  return itemOf(game, useI18n().locale);
}

export function isLocaleTag(value: string): value is Locale {
  return isLocale(value);
}
