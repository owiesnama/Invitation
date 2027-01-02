<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';

import MarketingLayout from '@/layouts/MarketingLayout.vue';
import ThemeCard from '@/pages/Marketing/ThemeCard.vue';
import type { Lang, ThemeCard as Theme } from '@/types';

/* The gallery: every theme in the library, each with a live demo in made-up details. */
const props = defineProps<{ lang: Lang; signed_in: boolean; other_language: string; themes: Theme[] }>();

const words = {
    ar: {
        title: 'تصاميم الدعوات',
        lead: 'كل تصميم بالعربية والإنجليزية، ويعمل على الهاتف. افتحوا عرض أيٍّ منها لتروا الدعوة كما يراها الضيوف، لزفاف أو لتخرج، بتفاصيل افتراضية. بعض المزايا، كالموسيقى والرسائل الصوتية والفيديو، حسب الباقة.',
        compare: 'قارن الباقات',
    },
    en: {
        title: 'Invitation designs',
        lead: 'Every design is in Arabic and English and works on a phone. Open any demo to see the invitation as guests do, for a wedding or a graduation, with made-up details. Some features, such as music, voice notes and videos, depend on the package.',
        compare: 'Compare the packages',
    },
};
const t = computed(() => words[props.lang]);
const pricing = computed(() => (props.lang === 'ar' ? '/pricing' : '/en/pricing'));
</script>

<template>
    <MarketingLayout :lang="lang" :signed-in="signed_in" :other-language="other_language" current="templates">
        <div class="mx-auto grid max-w-6xl gap-8 px-4 pt-12 pb-16">
            <header class="grid max-w-3xl gap-3">
                <h1 class="text-3xl leading-snug font-bold sm:text-4xl">{{ t.title }}</h1>
                <p class="text-lg text-ui-muted">
                    {{ t.lead }}
                    <Link
                        :href="pricing"
                        class="inline-flex min-h-11 items-center rounded-sm font-medium text-ui-primary underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary"
                        data-testid="pricing-link"
                        >{{ t.compare }}</Link
                    >
                </p>
            </header>
            <ul class="grid gap-6 sm:grid-cols-2 lg:grid-cols-3" data-testid="themes">
                <li v-for="theme in themes" :key="theme.slug" class="grid">
                    <ThemeCard :theme="theme" :lang="lang" />
                </li>
            </ul>
        </div>
    </MarketingLayout>
</template>
