import { mount } from 'svelte';
import '@fontsource-variable/geologica/full.css';
import '@fontsource-variable/jetbrains-mono/wght.css';
import './app.css';
import App from './App.svelte';

export default mount(App, { target: document.getElementById('app')! });
