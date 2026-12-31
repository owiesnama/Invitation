<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';

import type { Paginated } from '@/types';

/* A list's pages. The paginator's own labels for the first and last link are English HTML, so they are written here. */
const props = defineProps<{
    page: Paginated<unknown>;
    /** What the pages are of, for screen readers. */
    label: string;
    /** The list's section, brought into view on another page rather than the top of the page. */
    scrollTo?: string;
}>();

const numbers = computed(() => props.page.links.slice(1, -1));

function bringIntoView() {
    if (props.scrollTo) document.getElementById(props.scrollTo)?.scrollIntoView({ block: 'start' });
}

const step =
    'inline-flex min-h-11 items-center justify-center rounded-full border px-4.5 text-sm font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const number =
    'inline-flex min-h-11 min-w-11 items-center justify-center rounded-full px-2 text-sm tabular-nums focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
</script>

<template>
    <nav v-if="page.last_page > 1" class="flex items-center justify-between gap-2" :aria-label="label" data-testid="pagination">
        <Link
            v-if="page.prev_page_url"
            :href="page.prev_page_url"
            rel="prev"
            :class="[step, 'border-gold text-gold']"
            :preserve-scroll="Boolean(scrollTo)"
            @success="bringIntoView"
            >السابق</Link
        >
        <span v-else :class="[step, 'border-line text-muted']" aria-disabled="true">السابق</span>

        <span class="text-sm text-muted sm:hidden">
            صفحة <span class="tabular-nums">{{ page.current_page }}</span> من <span class="tabular-nums">{{ page.last_page }}</span>
        </span>
        <ol class="hidden flex-wrap items-center justify-center gap-1 sm:flex">
            <li v-for="(link, index) in numbers" :key="index">
                <span v-if="!link.url" :class="[number, 'text-muted']" aria-hidden="true">…</span>
                <span v-else-if="link.active" :class="[number, 'bg-gold font-bold text-card']" aria-current="page">{{ link.page }}</span>
                <Link
                    v-else
                    :href="link.url"
                    :class="[number, 'text-ink hover:text-gold']"
                    :aria-label="`صفحة ${link.page}`"
                    :preserve-scroll="Boolean(scrollTo)"
                    @success="bringIntoView"
                    >{{ link.page }}</Link
                >
            </li>
        </ol>

        <Link
            v-if="page.next_page_url"
            :href="page.next_page_url"
            rel="next"
            :class="[step, 'border-gold text-gold']"
            :preserve-scroll="Boolean(scrollTo)"
            @success="bringIntoView"
            >التالي</Link
        >
        <span v-else :class="[step, 'border-line text-muted']" aria-disabled="true">التالي</span>
    </nav>
</template>
