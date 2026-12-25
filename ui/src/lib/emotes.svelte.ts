// The favourite emotes: the user's choice, kept by the server for all devices, else the default ones.
import { api } from './api';
import { DEFAULT_FAVOURITES, EMOTES, MAX_FAVOURITES } from './actionlists';
import { actions } from './actions.svelte';
import { i18n, t } from './i18n/index.svelte';
import type { MessageKey } from './i18n/en';

class Emotes {
  /** A choice on its way to the server; undefined: the server's holds. */
  #pending = $state.raw<string[] | null | undefined>(undefined);
  #saves = 0;
  #queue: Promise<unknown> = Promise.resolve();
  #chosen = $derived(this.#pending === undefined ? (actions.info?.emote_favourites ?? null) : this.#pending);

  /** All emotes by their names in the current language; soft hyphens do not count. */
  all = $derived.by(() => {
    const name = (e: string) => t(`emote.${e}` as MessageKey).replaceAll('\u00ad', '');
    const { compare } = new Intl.Collator(i18n.locale.id);
    return [...EMOTES].sort((a, b) => compare(name(a), name(b)));
  });
  /** In the same order as the others, however they were picked. */
  favourites = $derived(this.all.filter((e) => (this.#chosen ?? DEFAULT_FAVOURITES).includes(e)).slice(0, MAX_FAVOURITES));
  /** All others. */
  rest = $derived(this.all.filter((e) => !this.favourites.includes(e)));
  full = $derived(this.favourites.length >= MAX_FAVOURITES);
  isDefault = $derived(this.favourites.length === DEFAULT_FAVOURITES.length && DEFAULT_FAVOURITES.every((e) => this.favourites.includes(e)));

  toggle(emote: string): Promise<void> {
    const now = this.favourites;
    if (now.includes(emote)) return this.#save(now.filter((e) => e !== emote));
    return this.full ? Promise.resolve() : this.#save([...now, emote]);
  }

  reset(): Promise<void> {
    return this.#save(null);
  }

  /** One after the other, so that quick taps arrive in order. */
  async #save(favourites: string[] | null) {
    this.#pending = favourites;
    const save = ++this.#saves;
    const sent = this.#queue.then(() => api.putConfig({ emotes: { favourites } }));
    this.#queue = sent.catch(() => {});
    try {
      await sent;
    } finally {
      if (save === this.#saves) {
        await actions.refresh();
        if (save === this.#saves) this.#pending = undefined;
      }
    }
  }
}

export const emotes = new Emotes();
