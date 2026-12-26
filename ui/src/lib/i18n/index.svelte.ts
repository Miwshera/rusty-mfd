// Translations. English is the source (en.ts); a language is one file that translates what it
// can, and falls back to English for the rest. To add one: copy de.ts, translate, list it in
// LOCALES below.
//
// The choice is per device (localStorage), and `?lang=de` overrides it, like `?profile=`. Without a
// choice the language of the browser or system applies; it is not stored, so it follows a change there.

import { en, type MessageKey } from './en';
import { de } from './de';
import { es } from './es';
import { fr } from './fr';
import { pl } from './pl';
import { preferredLanguage } from '../language';
import type { Locale } from './types';
import type { FieldDef } from '../types';

// The catalog's labels are English; these few replace it where the game's own abbreviation
// would be read as something else (PROX is also the proximity alert on the warning panel).
export const ENGLISH: Locale = {
  id: 'en',
  name: 'English',
  messages: en,
  fields: { ifcs_prox_assist: ['PROX ASSIST', 'Proximity Assist'] },
};
export const LOCALES: Locale[] = [ENGLISH, de, es, fr, pl];

const KEY = 'rusty-mfd.lang';
const byId = (id: string | null | undefined) => LOCALES.find((l) => l.id === id);

class I18n {
  locale = $state<Locale>(
    byId(new URLSearchParams(location.search).get('lang')) ??
      byId(localStorage.getItem(KEY)) ??
      byId(preferredLanguage(navigator.languages, LOCALES.map((l) => l.id))) ??
      ENGLISH,
  );

  set(id: string): void {
    const next = byId(id);
    if (!next) return;
    this.locale = next;
    localStorage.setItem(KEY, id);
  }
}

export const i18n = new I18n();

$effect.root(() => {
  $effect(() => {
    document.documentElement.lang = i18n.locale.id;
  });
});

/** The text for `key`, with `{name}` replaced by `params.name`. */
export function t(key: MessageKey, params?: Record<string, string | number>): string {
  const text = i18n.locale.messages[key] ?? en[key];
  return params ? text.replace(/\{(\w+)\}/g, (m, name) => (name in params ? String(params[name]) : m)) : text;
}

/** Whether `key` exists, for keys built at run time (alerts by id). */
export function has(key: string): key is MessageKey {
  return key in en;
}

/** How long ago, short and in whole minutes or hours: "2 min. ago", "vor 2 Min.". From 60 s on. */
function ago(seconds: number): string {
  const format = new Intl.RelativeTimeFormat(i18n.locale.id, { style: 'short' });
  return seconds < 3600 ? format.format(-Math.floor(seconds / 60), 'minute') : format.format(-Math.floor(seconds / 3600), 'hour');
}

/** When the remembered place was last certain: "Last seen 2 min. ago". */
export function lastSeen(seconds: number): string {
  return seconds < 60 ? t('location.last_now') : t('location.last_seen', { age: ago(seconds) });
}

/** A catalog field's short label. */
export function fieldLabel(def: FieldDef | undefined, id: string): string {
  return i18n.locale.fields?.[id]?.[0] ?? def?.label ?? id;
}

/** A catalog field's long label (tooltips, explorer). */
export function fieldLongLabel(def: FieldDef | undefined, id: string): string {
  return i18n.locale.fields?.[id]?.[1] ?? def?.long_label ?? def?.label ?? id;
}

/** A state or enum text from the game ("ON", "HAZARDOUS", "Driver"), translated if known. */
export function value(text: string | undefined): string | undefined {
  return text === undefined ? undefined : (i18n.locale.values?.[text] ?? text);
}
