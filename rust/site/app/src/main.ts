// Global styles first, so component styles come after them in the built app.css.
import './ui/tokens.css';
import './styles/global.css';
import { mount } from 'svelte';
import App from './App.svelte';

mount(App, { target: document.body });
