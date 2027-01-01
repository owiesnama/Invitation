<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, provide, ref, watchEffect } from 'vue';

import { fitNames } from '@/invitation/fitNames';
import {
    DEMO,
    OWN_RSVP,
    OWN_WISH_NAME,
    PREVIEWING,
    RSVPS_FULL,
    RSVPS_OPEN,
    START_LANG,
    WISH_MEDIA,
    WISHES_FULL,
    WISHES_OPEN,
} from '@/invitation/preview';
import { buttonClass } from '@/platform/button';
import { themeComponent } from '@/themes';
import type { Lang, Look, MediaKind, ThemeProps } from '@/types';

/* A theme's live demo on the marketing site: the theme as guests see it, drawn with made-up details, with forms that
   send nothing. It opens in its address's language and leaves the one a guest chose on a real invitation alone. The
   title and the rest of the head are the server's. */
const props = defineProps<
    ThemeProps & {
        lang: Lang;
        theme: string;
        /** The theme's name in the page's language. */
        name: string;
        look: Look;
        wish_media: MediaKind[];
        gallery: string;
        /** `/start` with the theme, which sends each visitor on. */
        start: string;
        /** Signed out while sign-up is closed, where `/start` leads to asking to join. */
        asks_to_join: boolean;
    }
>();

const Theme = computed(() => themeComponent(props.theme));

provide(PREVIEWING, true);
provide(DEMO, true);
provide(START_LANG, props.lang);
provide(WISHES_OPEN, true);
provide(WISHES_FULL, false);
provide(WISH_MEDIA, computed(() => props.wish_media));
provide(RSVPS_OPEN, ref(true));
provide(RSVPS_FULL, ref(false));
provide(OWN_RSVP, ref(null));
provide(OWN_WISH_NAME, ref(null));

/* The theme's default look, set as `Invitation.vue` sets a couple's: outside any layer, on the page, its body and the
   theme's root. */
const look = document.createElement('style');
watchEffect(() => {
    const tokens = Object.entries(props.look.tokens).map(([token, value]) => `${token}: ${value};`);
    look.textContent = tokens.length ? `:root, body, .theme-${props.theme} { ${tokens.join(' ')} }` : '';
});
onMounted(() => document.head.append(look));
onBeforeUnmount(() => look.remove());

/* The bar stays on top, so whatever a theme scrolls into view (its dock's sections, an anchor) stops below it, with a
   little room. */
const bar = ref<HTMLElement | null>(null);
const padding = new ResizeObserver(() => {
    document.documentElement.style.scrollPaddingTop = `${(bar.value?.offsetHeight ?? 0) + 12}px`;
});
onMounted(() => bar.value && padding.observe(bar.value));
onBeforeUnmount(() => {
    padding.disconnect();
    document.documentElement.style.removeProperty('scroll-padding-top');
});

fitNames(() => props.wedding);

const words = {
    ar: {
        demo: 'تصميم تجريبي بتفاصيل افتراضية',
        between: '، ',
        package: 'بعض المزايا حسب الباقة.',
        gallery: 'كل التصاميم',
        use: 'استخدم هذا التصميم',
        join: 'اطلب الانضمام',
    },
    en: {
        demo: 'A demo with made-up details',
        between: ': ',
        package: 'Some features depend on the package.',
        gallery: 'All designs',
        use: 'Use this design',
        join: 'Ask to join',
    },
};
const t = computed(() => words[props.lang]);
</script>

<template>
    <!-- Links out are plain: each page they lead to is drawn afresh, without the theme's styles and faces. -->
    <aside
        ref="bar"
        class="sticky top-0 z-50 border-b border-ui-divider bg-ui-raised font-ui text-ui-text"
        :lang="lang"
        :dir="lang === 'ar' ? 'rtl' : 'ltr'"
        :aria-label="t.demo"
        data-testid="demo-bar"
    >
        <div class="mx-auto flex max-w-6xl flex-wrap items-center gap-x-4 px-3 py-1">
            <p class="basis-full pt-1 text-sm sm:flex-1 sm:basis-auto sm:pt-0">
                <span class="font-bold">{{ name }}</span>{{ t.between }}{{ t.demo }}. <span data-testid="demo-package">{{ t.package }}</span>
            </p>
            <a
                :href="gallery"
                class="inline-flex min-h-11 items-center rounded-lg px-1 text-ui-primary underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
                >{{ t.gallery }}</a
            >
            <a :href="start" rel="nofollow" :class="[buttonClass('primary'), 'ms-auto sm:ms-0']" data-testid="use-design">{{
                asks_to_join ? t.join : t.use
            }}</a>
        </div>
    </aside>

    <component :is="Theme" :occasion="occasion" :wedding="wedding" :approved_wishes="approved_wishes" :own_wish="own_wish" :photo="photo" :music="music" />
</template>
