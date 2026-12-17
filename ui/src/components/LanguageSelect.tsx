import { LOCALES, type Locale, useI18n } from "../i18n";
import { Select } from "../primitives";

const OPTIONS = (Object.keys(LOCALES) as Locale[]).map((value) => ({
  value,
  label: LOCALES[value].name,
}));

/** Compact in the header, with its label and a hint in the desktop settings. */
export function LanguageSelect({ compact = false }: { compact?: boolean }) {
  const { m, locale, setLocale } = useI18n();
  return (
    <Select
      label={m.app.language}
      hideLabel={compact}
      {...(compact ? {} : { hint: m.desktop.languageHint })}
      size={compact ? "sm" : "md"}
      value={locale}
      options={OPTIONS}
      onChange={setLocale}
    />
  );
}
