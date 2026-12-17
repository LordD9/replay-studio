import { LOCALES, type Locale, useI18n } from "../i18n";
import { Select } from "../primitives";

const OPTIONS = (Object.keys(LOCALES) as Locale[]).map((value) => ({
  value,
  label: LOCALES[value].name,
}));

/** Bare in the header, labelled in the account menu, with a hint in the desktop settings. */
export function LanguageSelect({ place = "settings" }: { place?: "header" | "menu" | "settings" }) {
  const { m, locale, setLocale } = useI18n();
  return (
    <Select
      label={m.app.language}
      hideLabel={place === "header"}
      {...(place === "settings" ? { hint: m.desktop.languageHint } : {})}
      size={place === "settings" ? "md" : "sm"}
      value={locale}
      options={OPTIONS}
      onChange={setLocale}
    />
  );
}
