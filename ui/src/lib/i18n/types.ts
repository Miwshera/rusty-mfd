import type { Messages } from './en';

export interface Locale {
  /** BCP 47 code, also set as `<html lang>`. */
  id: string;
  /** The language's own name, for the language menu. */
  name: string;
  /** UI texts. A missing key falls back to English. */
  messages: Partial<Messages>;
  /** Catalog field labels by field id: `[short, long]`. Missing: the catalog's English. */
  fields?: Record<string, [string, string]>;
  /** Texts the game sends for states and enum values ("ON", "HAZARDOUS"). */
  values?: Record<string, string>;
}
