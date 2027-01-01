<script setup lang="ts">
import { computed } from 'vue';

import { buttonClass } from '@/platform/button';
import type { Lang, ThemeCard } from '@/types';

/* A theme in the gallery or on the landing page: its share card drawn with the sample details, its name and
   description, its colours, the packages that include it and the way into its demo. The demo is a plain link, a full
   load, so the theme's styles and faces come with it. */
const props = withDefaults(defineProps<{ theme: ThemeCard; lang: Lang; heading?: 'h2' | 'h3'; packages?: boolean }>(), {
    heading: 'h2',
    packages: true,
});

const words = {
    ar: { demo: 'شاهد العرض', of: 'لتصميم', every: 'في كل الباقات' },
    en: { demo: 'See the demo', of: 'of', every: 'In every package' },
};
const t = computed(() => words[props.lang]);

/** «في باقة «مميّزة»», «في باقتي «مميّزة» و«فاخرة»» / "In the Standard and Premium packages". */
const included = computed(() => {
    const names = props.theme.packages;
    if (props.theme.in_every_package) return t.value.every;
    if (names.length === 0) return '';
    if (props.lang === 'en') {
        const list = names.length === 1 ? names[0] : `${names.slice(0, -1).join(', ')} and ${names[names.length - 1]}`;
        return `In the ${list} package${names.length === 1 ? '' : 's'}`;
    }
    const quoted = names.map((name) => `«${name}»`).join(' و');
    const word = names.length === 1 ? 'باقة' : names.length === 2 ? 'باقتي' : 'باقات';

    return `في ${word} ${quoted}`;
});
</script>

<template>
    <article class="grid grid-rows-[auto_1fr] overflow-hidden rounded-xl border border-ui-divider bg-ui-raised text-ui-text" :data-theme="theme.slug">
        <a :href="theme.demo" tabindex="-1" aria-hidden="true" class="block bg-ui-surface">
            <img :src="theme.picture" width="600" height="315" loading="lazy" decoding="async" alt="" class="aspect-[1200/630] w-full object-cover" />
        </a>
        <div class="flex flex-col gap-3 p-5">
            <component :is="heading" class="text-xl leading-snug font-bold">{{ theme.name }}</component>
            <p class="text-ui-muted">{{ theme.description }}</p>
            <ul class="flex flex-wrap gap-1.5" aria-hidden="true">
                <li
                    v-for="swatch in theme.swatches"
                    :key="swatch"
                    class="size-6 rounded-full border border-ui-control"
                    :style="{ backgroundColor: swatch }"
                />
            </ul>
            <p v-if="packages && included" class="text-sm font-medium" data-testid="packages">{{ included }}</p>
            <a :href="theme.demo" :class="[buttonClass('secondary'), 'mt-auto self-start']" data-testid="demo-link"
                >{{ t.demo }} <span class="sr-only">{{ t.of }} {{ theme.name }}</span></a
            >
        </div>
    </article>
</template>
