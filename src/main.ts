import { mount } from 'svelte';
import '@fontsource-variable/geologica/full.css';
import '@fontsource-variable/jetbrains-mono/wght.css';
import './app.css';
import App from './App.svelte';
import { applyTheme, cachedTheme } from './lib/theme/theme';

applyTheme(cachedTheme());

if (import.meta.env.PROD) {
  window.addEventListener('contextmenu', (e) => e.preventDefault(), { capture: true });
  window.addEventListener(
    'keydown',
    (e) => {
      const k = e.key.toLowerCase();
      const blocked =
        e.key === 'F5' ||
        e.key === 'F12' ||
        e.key === 'F3' ||
        ((e.ctrlKey || e.metaKey) && ['r', 'p', 's', 'u', 'f', 'g', 'j'].includes(k)) ||
        ((e.ctrlKey || e.metaKey) && e.shiftKey && ['i', 'c', 'j', 'r'].includes(k)) ||
        (e.altKey && (e.key === 'ArrowLeft' || e.key === 'ArrowRight'));
      if (blocked) e.preventDefault();
    },
    { capture: true },
  );
}

export default mount(App, { target: document.getElementById('app')! });
