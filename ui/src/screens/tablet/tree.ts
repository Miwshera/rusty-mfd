// How the panels of a tablet screen share it: columns and rows, nested. The places come from the
// screen, the heights from the panels: a panel keeps its height wherever the user puts it.

export interface Box {
  dir: 'row' | 'col';
  items: Node[];
  /** Share of the width among its neighbours in a row. */
  w?: number;
  /** An alert stands on top of this column and takes its room from the panels below it. */
  alert?: boolean;
}
export type Node = string | Box;

/** A share of the free height, and the least height in design pixels. */
export type Size = [grow: number, min: number];

export const GAP = 9;

export const row = (...items: Node[]): Box => ({ dir: 'row', items });
export const col = (w: number, ...items: Node[]): Box => ({ dir: 'col', w, items });
/** The same, with the alerts on top. */
export const alertCol = (w: number, ...items: Node[]): Box => ({ dir: 'col', w, items, alert: true });

/** Without the places that have no panel now, and the columns and rows left empty by that. */
export function prune(node: Node, has: (id: string) => boolean): Node | null {
  if (typeof node === 'string') return has(node) ? node : null;
  const items = node.items.map((n) => prune(n, has)).filter((n) => n !== null);
  return items.length ? { ...node, items } : null;
}

/** The height of a place: that of its panel, or of the panels in it. */
export function sizeOf(node: Node, panel: (slot: string) => Size): Size {
  if (typeof node === 'string') return panel(node);
  const all = node.items.map((n) => sizeOf(n, panel));
  if (node.dir === 'row') return [Math.max(...all.map((s) => s[0])), Math.max(...all.map((s) => s[1]))];
  return [all.reduce((a, s) => a + s[0], 0), all.reduce((a, s) => a + s[1], 0) + GAP * (all.length - 1)];
}
