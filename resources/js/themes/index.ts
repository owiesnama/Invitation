import { defineAsyncComponent } from 'vue';
import type { Component } from 'vue';

/* The theme library. A theme is a folder here holding a Theme.vue and a theme.json; nothing else needs to know
   about it. See README.md in this folder for what a theme receives and may use. */
const layouts = import.meta.glob<{ default: Component }>('./*/Theme.vue');

export const DEFAULT_THEME = 'gold';

export function themeComponent(slug: string): Component {
    const load = layouts[`./${slug}/Theme.vue`] ?? layouts[`./${DEFAULT_THEME}/Theme.vue`];

    return defineAsyncComponent(load);
}
