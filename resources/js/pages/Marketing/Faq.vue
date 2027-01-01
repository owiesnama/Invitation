<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

import type { Question } from '@/pages/Marketing/faq';

/* The FAQ as disclosures: a `details` each, whose `summary` the browser makes a button that says whether it is open,
   so the questions read as a list and each answer opens where it is asked. */
defineProps<{ questions: Question[] }>();

const link =
    'inline-flex min-h-11 items-center rounded-lg text-ui-primary underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary';
</script>

<template>
    <ul class="grid gap-3" data-testid="faq">
        <li v-for="question in questions" :key="question.id">
            <details :id="`q-${question.id}`" class="group scroll-mt-4 rounded-xl border border-ui-divider bg-ui-raised">
                <summary
                    class="flex min-h-11 cursor-pointer list-none items-center justify-between gap-4 rounded-xl px-5 py-3 font-bold focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary [&::-webkit-details-marker]:hidden"
                >
                    <span>{{ question.question }}</span>
                    <span class="grid size-6 shrink-0 place-items-center rounded-full border border-ui-control text-ui-primary transition-transform group-open:rotate-45 motion-reduce:transition-none" aria-hidden="true">+</span>
                </summary>
                <div class="grid gap-2 px-5 pb-4 text-ui-text">
                    <p v-for="(paragraph, index) in question.answer" :key="index">{{ paragraph }}</p>
                    <ul v-if="question.items?.length" class="grid gap-1 ps-5">
                        <li v-for="item in question.items" :key="item" class="list-disc">{{ item }}</li>
                    </ul>
                    <template v-if="question.link">
                        <!-- A section of the same page is a plain link, which the browser scrolls to. -->
                        <a v-if="question.link.href.startsWith('#')" :href="question.link.href" :class="[link, 'justify-self-start']">{{ question.link.text }}</a>
                        <Link v-else :href="question.link.href" :class="[link, 'justify-self-start']">{{ question.link.text }}</Link>
                    </template>
                </div>
            </details>
        </li>
    </ul>
</template>
