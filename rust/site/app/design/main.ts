// Dev only: the design system page at /design.html. It loads the design system's tokens, not the
// live site's styles/global.css.
import '../src/ui/tokens.css';
import { mount } from 'svelte';
import DesignSystem from './DesignSystem.svelte';

mount(DesignSystem, { target: document.body });
