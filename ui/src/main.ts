// First: brings this device's settings along after a change of the port.
import './lib/move';
import { mount } from 'svelte';
// Bundled, not loaded from Google: the display works offline and contacts no one.
import '@fontsource/barlow-condensed/500.css';
import '@fontsource/barlow-condensed/600.css';
import '@fontsource/barlow-condensed/700.css';
import '@fontsource/barlow/400.css';
import '@fontsource/barlow/500.css';
import '@fontsource/barlow/600.css';
import './app.css';
import App from './App.svelte';

export default mount(App, { target: document.getElementById('app')! });
