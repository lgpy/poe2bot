// Dev only: the design system page at /design.html. It loads the design system's tokens, not the
// live site's styles/global.css.
import '../src/ui/tokens.css';
import './fonts/fonts.css';
import { mount } from 'svelte';
import fontUrl from '../../fontin-smallcaps.ttf?url';
import DesignSystem from './DesignSystem.svelte';

// The live site serves the font next to app.css; here it comes from rust/site directly.
const font = new FontFace('Fontin SmallCaps', `url(${fontUrl})`);
document.fonts.add(font);
void font.load();

mount(DesignSystem, { target: document.body });
