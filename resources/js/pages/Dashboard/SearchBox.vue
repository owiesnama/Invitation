<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ref, useId, watch } from 'vue';

import Button from '@/platform/Button.vue';

/* A list's search. Searching or clearing starts again at the first page, keeping the list's other filters. */
const props = defineProps<{
    /** The list's address, without its query. */
    href: string;
    /** The search shown, as the server read it. */
    q: string;
    /** The other filters to keep, such as the tab. */
    keep: Record<string, string | undefined>;
    label: string;
    placeholder: string;
}>();

const term = ref(props.q);
watch(
    () => props.q,
    (q) => (term.value = q),
);

function search(q: string) {
    const query = Object.fromEntries(Object.entries({ ...props.keep, q: q.trim() || undefined }).filter(([, value]) => value !== undefined));
    router.get(props.href, query, { preserveScroll: true, preserveState: true });
}

function clear() {
    term.value = '';
    search('');
}

const id = useId();
</script>

<template>
    <form role="search" class="grid gap-1" @submit.prevent="search(term)">
        <label :for="id" class="text-sm font-medium">{{ label }}</label>
        <div class="flex gap-2">
            <div class="relative min-w-0 flex-1">
                <input
                    :id="id"
                    v-model="term"
                    type="search"
                    dir="auto"
                    maxlength="100"
                    enterkeyhint="search"
                    autocomplete="off"
                    :placeholder="placeholder"
                    class="min-h-11 w-full rounded-lg border border-ui-control bg-ui-raised py-2 pr-3 pl-11 text-base text-ui-text placeholder:text-ui-muted focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ui-primary [&::-webkit-search-cancel-button]:hidden"
                    data-testid="search-input"
                />
                <!-- The dashboard is right to left; the field takes its direction from the text, so the button and its room are placed on the left whichever way the text runs. -->
                <button
                    v-if="term"
                    type="button"
                    class="absolute inset-y-0 left-0 inline-flex w-11 cursor-pointer items-center justify-center rounded-lg text-xl text-ui-muted hover:text-ui-primary focus-visible:outline-2 focus-visible:outline-ui-primary"
                    aria-label="مسح البحث"
                    data-testid="search-clear"
                    @click="clear"
                >
                    ×
                </button>
            </div>
            <Button type="submit">بحث</Button>
        </div>
    </form>
</template>
