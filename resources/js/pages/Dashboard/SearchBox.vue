<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ref, useId, watch } from 'vue';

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
        <label :for="id" class="text-sm text-muted">{{ label }}</label>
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
                    class="min-h-11 w-full rounded-md border border-field bg-paper py-2.5 pr-3 pl-11 text-base text-ink outline-none focus-visible:border-gold focus-visible:ring-2 focus-visible:ring-gold-light [&::-webkit-search-cancel-button]:hidden"
                    data-testid="search-input"
                />
                <!-- The dashboard is right to left; the field takes its direction from the text, so the button and its room are placed on the left whichever way the text runs. -->
                <button
                    v-if="term"
                    type="button"
                    class="absolute inset-y-0 left-0 inline-flex w-11 cursor-pointer items-center justify-center text-xl text-muted hover:text-gold focus-visible:outline-2 focus-visible:outline-gold"
                    aria-label="مسح البحث"
                    data-testid="search-clear"
                    @click="clear"
                >
                    ×
                </button>
            </div>
            <button
                type="submit"
                class="inline-flex min-h-11 cursor-pointer items-center justify-center rounded-full border border-gold bg-gold px-5 text-sm font-medium text-card focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold"
            >
                بحث
            </button>
        </div>
    </form>
</template>
