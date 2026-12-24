// A page that stays open while RustyMFD is updated keeps running its old code: it only connects
// again. So after every new connection it compares its script with the one the server has now.

const script = /\/assets\/index-[\w-]+\.js/;
const own = typeof document === 'undefined' ? undefined : script.exec(document.querySelector<HTMLScriptElement>('script[type=module][src]')?.src ?? '')?.[0];

/** Loads the page again if the server brings another version of it. */
export async function reloadIfOutdated(): Promise<void> {
  if (!own) return; // the development server has no built script
  try {
    const res = await fetch('/', { cache: 'no-store' });
    const now = res.ok ? script.exec(await res.text())?.[0] : undefined;
    if (now && now !== own) location.reload();
  } catch {
    // Gone again: the next connection asks once more.
  }
}
