<script setup lang="ts">
import { computed } from 'vue';

import MarketingLayout from '@/layouts/MarketingLayout.vue';
import ThemeCard from '@/pages/Marketing/ThemeCard.vue';
import type { Lang, ThemeCard as Theme } from '@/types';

/* The gallery: every theme in the library, each with a live demo in made-up details. */
const props = defineProps<{ lang: Lang; signed_in: boolean; other_language: string; themes: Theme[] }>();

const words = {
    ar: {
        title: 'تصاميم الدعوات',
        lead: 'كل تصميم بالعربية والإنجليزية، ويعمل على الهاتف. افتحا عرض أيٍّ منها لتريا الدعوة كما يراها الضيوف، بتفاصيل افتراضية. بعض المزايا، كالموسيقى والرسائل الصوتية والفيديو، حسب الباقة.',
    },
    en: {
        title: 'Invitation designs',
        lead: 'Every design is in Arabic and English and works on a phone. Open any demo to see the invitation as guests do, with made-up details. Some features, such as music, voice notes and videos, depend on the package.',
    },
};
const t = computed(() => words[props.lang]);
</script>

<template>
    <MarketingLayout :lang="lang" :signed-in="signed_in" :other-language="other_language" current="templates">
        <div class="mx-auto grid max-w-6xl gap-8 px-4 pt-12 pb-16">
            <header class="grid max-w-3xl gap-3">
                <h1 class="text-3xl leading-snug font-bold sm:text-4xl">{{ t.title }}</h1>
                <p class="text-lg text-ui-muted">{{ t.lead }}</p>
            </header>
            <ul class="grid gap-6 sm:grid-cols-2 lg:grid-cols-3" data-testid="themes">
                <li v-for="theme in themes" :key="theme.slug" class="grid">
                    <ThemeCard :theme="theme" :lang="lang" />
                </li>
            </ul>
        </div>
    </MarketingLayout>
</template>
