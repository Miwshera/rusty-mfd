// Whether this device shows the buttons of the game actions. A display one can only look at has no
// use for them; "always" brings them back, for example for the mouse. A choice per device.

import { display } from './profile.svelte';

export type ControlSetting = 'auto' | 'always' | 'never';
export const CONTROL_SETTINGS: ControlSetting[] = ['auto', 'always', 'never'];

const KEY = 'rusty-mfd.controls';

class Controls {
  setting = $state<ControlSetting>(
    (() => {
      const stored = localStorage.getItem(KEY) as ControlSetting;
      return CONTROL_SETTINGS.includes(stored) ? stored : 'auto';
    })(),
  );
  shown = $derived(this.setting === 'auto' ? display.touch : this.setting === 'always');

  set(value: ControlSetting): void {
    this.setting = value;
    localStorage.setItem(KEY, value);
  }
}

export const controls = new Controls();
