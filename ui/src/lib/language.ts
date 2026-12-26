// The language to start with while nobody has chosen one on this device.

const primary = (tag: string) => tag.toLowerCase().split('-')[0];

/** The first of the `wanted` languages (`navigator.languages`) that is `available`, whatever its region: "de-AT" finds "de". */
export function preferredLanguage(wanted: readonly string[], available: readonly string[]): string | undefined {
  for (const tag of wanted) {
    const found = available.find((id) => id === primary(tag));
    if (found) return found;
  }
  return undefined;
}
