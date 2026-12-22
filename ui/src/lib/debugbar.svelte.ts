// The debug strip (frame rates, ping, server, shard), per device like the navigation bar:
// off by default. `?debug=top` overrides it, like `?rail=`.

export type DebugSetting = 'off' | 'top' | 'bottom';
export const DEBUG_SETTINGS: DebugSetting[] = ['off', 'top', 'bottom'];

const KEY = 'rusty-mfd.debug';
const valid = (v: string | null): v is DebugSetting => DEBUG_SETTINGS.includes(v as DebugSetting);

class DebugBar {
  setting = $state<DebugSetting>(
    (() => {
      const fromUrl = new URLSearchParams(location.search).get('debug');
      const stored = localStorage.getItem(KEY);
      return valid(fromUrl) ? fromUrl : valid(stored) ? stored : 'off';
    })(),
  );

  set(value: DebugSetting): void {
    this.setting = value;
    localStorage.setItem(KEY, value);
  }
}

export const debugBar = new DebugBar();
