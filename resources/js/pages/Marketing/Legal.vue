<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';

import MarketingLayout from '@/layouts/MarketingLayout.vue';
import Notice from '@/platform/Notice.vue';
import type { Lang } from '@/types';

/* The terms, privacy or refund policy, from `resources/legal/`. Its text is the owner's: while any of it is still to
   be supplied or approved, the page says it is a draft, and each «[للمالك: …]» / "[owner: …]" is marked where it
   stands, so the owner reads the page as visitors would and sees what is left. */
const props = defineProps<{
    lang: Lang;
    signed_in: boolean;
    other_language: string;
    policy: 'terms' | 'privacy' | 'refunds';
    text: { title: string; summary: string; sections: { heading: string; paragraphs: string[]; items: string[] }[] };
    /** The day the text last changed, as YYYY-MM-DD. */
    updated: string;
    draft: boolean;
    /** The help page's contact section. */
    help: string;
}>();

const words = {
    ar: {
        draft: 'مسودة: لم يُعتمد هذا النص بعد',
        draftText: 'ما بين المعقوفين المظلّلين ينتظر أن يكمله صاحب المنصة أو يعتمده.',
        updated: 'آخر تحديث:',
        contents: 'محتويات الصفحة',
        questions: 'لسؤال عن هذه الصفحة',
        contact: 'تواصل معنا',
        locale: 'ar-u-ca-gregory-nu-latn',
    },
    en: {
        draft: 'Draft: this text is not yet approved',
        draftText: 'The highlighted text in brackets is still to be supplied or approved by the platform’s owner.',
        updated: 'Last updated:',
        contents: 'On this page',
        questions: 'A question about this page?',
        contact: 'Contact us',
        locale: 'en-GB',
    },
};

const t = computed(() => words[props.lang]);
const updatedOn = computed(() =>
    new Intl.DateTimeFormat(t.value.locale, { dateStyle: 'long', timeZone: 'UTC' }).format(new Date(`${props.updated}T00:00:00Z`)),
);

// A marker runs from its bracket to the closing one, as `legal:check` reads it; odd parts are markers.
const MARKER = /(\[(?:للمالك|owner)[^\]]*\]?)/;
const parts = (line: string) => line.split(MARKER);

const link =
    'inline-flex min-h-11 items-center rounded-lg text-ui-primary underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary';
</script>

<template>
    <MarketingLayout :lang="lang" :signed-in="signed_in" :other-language="other_language" :current="policy">
        <article class="mx-auto grid max-w-3xl grid-cols-1 gap-8 px-4 pt-12 pb-16">
            <Notice v-if="draft" tone="warning" data-testid="draft">
                <p class="text-base font-bold">{{ t.draft }}</p>
                <p>{{ t.draftText }}</p>
            </Notice>

            <header class="grid gap-3">
                <h1 class="text-3xl leading-snug font-bold sm:text-4xl">{{ text.title }}</h1>
                <p class="text-lg text-ui-muted">{{ text.summary }}</p>
                <p class="text-sm text-ui-muted">
                    {{ t.updated }} <time :datetime="updated">{{ updatedOn }}</time>
                </p>
            </header>

            <nav :aria-label="t.contents" class="rounded-xl border border-ui-divider bg-ui-raised p-5">
                <h2 class="mb-2 text-base font-bold">{{ t.contents }}</h2>
                <ol class="grid list-decimal gap-0.5 ps-5 sm:grid-cols-2 sm:gap-x-8">
                    <li v-for="(section, index) in text.sections" :key="index">
                        <a :href="`#section-${index + 1}`" :class="link">{{ section.heading }}</a>
                    </li>
                </ol>
            </nav>

            <section
                v-for="(section, index) in text.sections"
                :id="`section-${index + 1}`"
                :key="index"
                :aria-labelledby="`section-${index + 1}-title`"
                class="grid scroll-mt-4 gap-3"
            >
                <h2 :id="`section-${index + 1}-title`" class="text-2xl font-bold">{{ index + 1 }}. {{ section.heading }}</h2>
                <p v-for="(paragraph, at) in section.paragraphs" :key="`p${at}`">
                    <template v-for="(part, n) in parts(paragraph)" :key="n">
                        <mark v-if="n % 2" class="rounded bg-ui-warning-wash box-decoration-clone px-1 text-ui-text ring-1 ring-ui-warning">{{ part }}</mark>
                        <template v-else>{{ part }}</template>
                    </template>
                </p>
                <ul v-if="section.items.length" class="grid gap-2">
                    <li v-for="(item, at) in section.items" :key="`i${at}`" class="flex gap-3">
                        <span class="mt-2.5 size-2 shrink-0 rounded-full bg-ui-primary" aria-hidden="true" />
                        <span>
                            <template v-for="(part, n) in parts(item)" :key="n">
                                <mark v-if="n % 2" class="rounded bg-ui-warning-wash box-decoration-clone px-1 text-ui-text ring-1 ring-ui-warning">{{ part }}</mark>
                                <template v-else>{{ part }}</template>
                            </template>
                        </span>
                    </li>
                </ul>
            </section>

            <p class="border-t border-ui-divider pt-6 text-ui-muted">
                {{ t.questions }}
                <Link :href="help" :class="link">{{ t.contact }}</Link>
            </p>
        </article>
    </MarketingLayout>
</template>
