<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, provide, ref, watchEffect } from 'vue';

import { fitNames } from '@/invitation/fitNames';
import {
    DEMO,
    DEMO_DETAILS,
    OWN_RSVP,
    OWN_WISH_NAME,
    PREVIEW_READY,
    PREVIEWING,
    RSVPS_FULL,
    RSVPS_OPEN,
    START_LANG,
    WISH_MEDIA,
    WISHES_FULL,
    WISHES_OPEN,
    type DemoDetails,
} from '@/invitation/preview';
import { buttonClass } from '@/platform/button';
import { themeComponent } from '@/themes';
import type { Lang, Look, MediaKind, Occasion, ThemeProps } from '@/types';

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
        /** Drawn in the landing page's phone: without its bar, and with the names and day typed there. */
        framed: boolean;
        /** The same demo with two names and with one. */
        demos: { occasion: Occasion; href: string }[];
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

/* What a visitor typed on the landing page, in place of the made-up details. A name is shown as typed in both
   languages, and lines that would contradict it (the made-up families, the date to reply by) are left out. */
const typed = ref<DemoDetails>({ groom: '', bride: '', day: '' });
const wedding = computed(() => {
    const { groom, bride, day } = typed.value;
    const wedding = { ...props.wedding };
    const blank = { ar: null, en: null };
    if (groom) wedding.groom = { ar: groom, en: groom };
    if (bride) wedding.bride = { ar: bride, en: bride };
    if (groom || bride) Object.assign(wedding, { groom_family: blank, bride_family: blank });
    if (day) Object.assign(wedding, { day, rsvp_by: blank });

    return wedding;
});
/* The made-up guests congratulate the couple by name. */
const wishes = computed(() => {
    const names = (['groom', 'bride'] as const).map((who) => [props.wedding[who]?.[props.lang] ?? '', wedding.value[who]?.[props.lang] ?? '']);

    return props.approved_wishes.map((wish) => ({
        ...wish,
        message: names.reduce((message, [sample, name]) => message?.replaceAll(sample, () => name) ?? null, wish.message),
    }));
});

async function receiveDetails(message: MessageEvent) {
    if (message.origin !== window.location.origin || message.source !== window.parent) return;
    if (message.data?.type !== DEMO_DETAILS) return;
    const named = typed.value.groom !== message.data.details.groom || typed.value.bride !== message.data.details.bride;
    typed.value = message.data.details;
    if (!named) return;
    await nextTick();
    // Scrolled by hand: `scrollIntoView` would scroll the landing page too.
    const name = document.querySelector('.couple-name')?.getBoundingClientRect();
    if (name) window.scrollTo({ top: window.scrollY + name.top - window.innerHeight * 0.35 });
}

let gone = false;
onMounted(async () => {
    if (!props.framed || window.parent === window) return;
    window.addEventListener('message', receiveDetails);
    // The theme is drawn once its own code arrives; until then the landing page keeps its picture up.
    while (!gone && !document.querySelector('.couple-name')) await new Promise(requestAnimationFrame);
    await Promise.race([document.fonts.ready, new Promise((resolve) => setTimeout(resolve, 1500))]);
    window.parent.postMessage({ type: PREVIEW_READY }, window.location.origin);
});
onBeforeUnmount(() => {
    gone = true;
    window.removeEventListener('message', receiveDetails);
});

fitNames(wedding);

const words = {
    ar: {
        demo: 'تصميم تجريبي بتفاصيل افتراضية',
        between: '، ',
        package: 'بعض المزايا حسب الباقة.',
        gallery: 'كل التصاميم',
        shownFor: 'اعرض التصميم لمناسبة',
        occasions: { wedding: 'زفاف', graduation: 'تخرج' } as Partial<Record<Occasion, string>>,
        use: 'استخدم هذا التصميم',
        join: 'اطلب الانضمام',
    },
    en: {
        demo: 'A demo with made-up details',
        between: ': ',
        package: 'Some features depend on the package.',
        gallery: 'All designs',
        shownFor: 'Show the design for',
        occasions: { wedding: 'A wedding', graduation: 'A graduation' } as Partial<Record<Occasion, string>>,
        use: 'Use this design',
        join: 'Ask to join',
    },
};
const t = computed(() => words[props.lang]);
</script>

<template>
    <!-- Links out are plain: each page they lead to is drawn afresh, without the theme's styles and faces. -->
    <aside
        v-if="!framed"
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
            <nav class="flex items-center gap-1" :aria-label="t.shownFor" data-testid="demo-occasions">
                <a
                    v-for="demo in demos"
                    :key="demo.occasion"
                    :href="demo.href"
                    :aria-current="demo.occasion === occasion ? 'page' : undefined"
                    class="inline-flex min-h-11 items-center rounded-lg px-2 text-ui-primary underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary aria-[current]:font-bold aria-[current]:underline"
                    >{{ t.occasions[demo.occasion] }}</a
                >
            </nav>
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

    <component :is="Theme" :occasion="occasion" :wedding="wedding" :approved_wishes="wishes" :own_wish="own_wish" :photo="photo" :music="music" />
</template>
